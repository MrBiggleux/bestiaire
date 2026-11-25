//! Statistiques d'une personne sur un dépôt : commits, lignes ajoutées et supprimées par
//! semaine (`/stats/contributors`), et compteurs de PR et d'issues sur la période (une
//! recherche GraphQL par compteur, toutes dans une seule requête, `issueCount` seul).
//!
//! GitHub calcule `/stats/contributors` en tâche de fond : tant qu'il n'est pas prêt, il répond
//! `202 Accepted` sans données. Le kit n'attend pas : il rend `computing: true` (compteurs
//! remplis, semaines vides) et l'application refait l'essai un peu plus tard.

use std::time::{SystemTime, UNIX_EPOCH};

use bestiaire_net::reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::checked;
use super::repos::{RepoRef, safe_name};
use super::util::{UnixTime, text};
use crate::atlassian::endpoint;
use crate::{Error, Result};

/// Période par défaut, en semaines.
pub const STATS_WEEKS: u32 = 12;
/// Période la plus longue : un an.
pub const MAX_STATS_WEEKS: u32 = 52;
/// Personnes proposées au choix (les plus actives de la période).
pub const MAX_STATS_CONTRIBUTORS: usize = 30;

const WEEK: i64 = 7 * 86_400;

/// Activité d'une semaine (début de la semaine, dimanche 00:00 UTC, comme GitHub).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WeekActivity {
    pub week: UnixTime,
    pub commits: u64,
    pub additions: u64,
    pub deletions: u64,
}

/// Compteurs de la période (recherche GitHub).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContributionCounts {
    /// PR ouvertes par la personne pendant la période.
    pub pulls_opened: u64,
    /// PR de la personne fusionnées pendant la période.
    pub pulls_merged: u64,
    /// PR d'autres personnes qu'elle a relues (mises à jour pendant la période).
    pub pulls_reviewed: u64,
    /// Issues ouvertes par la personne pendant la période.
    pub issues_opened: u64,
    /// Issues de la personne fermées pendant la période.
    pub issues_closed: u64,
}

/// Une personne qui a contribué pendant la période (pour la choisir).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContributorSummary {
    pub login: String,
    pub avatar_url: Option<String>,
    pub commits: u64,
}

/// Statistiques d'une personne sur un dépôt.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContributorStats {
    pub repo: String,
    pub login: String,
    pub weeks_count: u32,
    /// Semaines de la période, de la plus ancienne à la plus récente (vide si `computing`).
    pub weeks: Vec<WeekActivity>,
    pub commits: u64,
    pub additions: u64,
    pub deletions: u64,
    pub counts: ContributionCounts,
    /// Personnes actives pendant la période, les plus actives d'abord.
    pub contributors: Vec<ContributorSummary>,
    /// GitHub calcule encore les statistiques (réponse 202) : refaire l'essai plus tard.
    pub computing: bool,
}

/// Date `AAAA-MM-JJ` (UTC) d'un instant Unix, pour les qualificatifs de recherche.
pub(crate) fn search_date(time: UnixTime) -> String {
    let days = time.div_euclid(86_400);
    // Algorithme « civil from days » (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Recherches des compteurs ; `who` : un identifiant validé, ou `@me`.
pub(crate) fn count_queries(repo: &RepoRef, who: &str, since: &str) -> [(&'static str, String); 5] {
    let r = format!("repo:{}/{}", repo.owner, repo.name);
    [
        ("opened", format!("is:pr {r} author:{who} created:>={since}")),
        ("merged", format!("is:pr is:merged {r} author:{who} merged:>={since}")),
        (
            "reviewed",
            format!("is:pr {r} reviewed-by:{who} -author:{who} updated:>={since}"),
        ),
        ("issuesOpened", format!("is:issue {r} author:{who} created:>={since}")),
        (
            "issuesClosed",
            format!("is:issue is:closed {r} author:{who} closed:>={since}"),
        ),
    ]
}

/// Semaines et personnes de la période, tirées de la réponse de `/stats/contributors`.
pub(crate) fn weekly(
    contributors: &Value,
    login: &str,
    from: UnixTime,
) -> (Vec<WeekActivity>, Vec<ContributorSummary>) {
    let in_period = |c: &Value| -> Vec<WeekActivity> {
        c["weeks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| {
                let week = w["w"].as_i64()?;
                (week >= from).then(|| WeekActivity {
                    week,
                    commits: w["c"].as_u64().unwrap_or(0),
                    additions: w["a"].as_u64().unwrap_or(0),
                    deletions: w["d"].as_u64().unwrap_or(0),
                })
            })
            .collect()
    };
    let mut weeks = Vec::new();
    let mut people = Vec::new();
    for c in contributors.as_array().into_iter().flatten() {
        let Some(name) = text(&c["author"]["login"]) else {
            continue;
        };
        let activity = in_period(c);
        let commits: u64 = activity.iter().map(|w| w.commits).sum();
        if name.eq_ignore_ascii_case(login) {
            weeks = activity;
        }
        if commits > 0 {
            people.push(ContributorSummary {
                login: name,
                avatar_url: text(&c["author"]["avatar_url"]),
                commits,
            });
        }
    }
    weeks.sort_by_key(|w| w.week);
    people.sort_by(|a, b| b.commits.cmp(&a.commits).then_with(|| a.login.cmp(&b.login)));
    people.truncate(MAX_STATS_CONTRIBUTORS);
    (weeks, people)
}

fn now() -> UnixTime {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

impl GitHubApi {
    /// Statistiques de `login` (par défaut le compte lui-même) sur `repo` pendant les `weeks`
    /// dernières semaines ([`MAX_STATS_WEEKS`] au plus) : une requête REST et une requête
    /// GraphQL, en parallèle.
    pub async fn contributor_stats(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        login: Option<&str>,
        weeks: Option<u32>,
    ) -> Result<ContributorStats> {
        if let Some(login) = login {
            if !safe_name(login) {
                return Err(Error::invalid_input("login").detail(login));
            }
        }
        let weeks_count = weeks.unwrap_or(STATS_WEEKS).clamp(1, MAX_STATS_WEEKS);
        let from = now() - i64::from(weeks_count) * WEEK;
        let since = search_date(from);
        let who = login.unwrap_or("@me");

        let searches = count_queries(repo, who, &since);
        let fields: Vec<String> = searches
            .iter()
            .map(|(alias, _)| format!("{alias}: search(query: ${alias}, type: ISSUE, first: 0) {{ issueCount }}"))
            .collect();
        let params: Vec<String> = searches.iter().map(|(alias, _)| format!("${alias}: String!")).collect();
        let query = format!(
            "query({}) {{\n  viewer {{ login }}\n  {}\n}}",
            params.join(", "),
            fields.join("\n  ")
        );
        let variables: serde_json::Map<String, Value> = searches
            .iter()
            .map(|(alias, q)| (alias.to_string(), json!(q)))
            .collect();

        let url = endpoint(&account.api_url(), &format!("{}/stats/contributors", repo.path()), &[])?;
        let (data, reply) = futures_util::future::join(
            self.graphql_data(account, &query, Value::Object(variables), None),
            self.rest(account, Method::GET, url, None),
        )
        .await;
        let data = data?;
        let reply = reply?;
        let login = login
            .map(str::to_owned)
            .or_else(|| text(&data["viewer"]["login"]))
            .unwrap_or_default();
        let count = |alias: &str| data[alias]["issueCount"].as_u64().unwrap_or(0);
        let counts = ContributionCounts {
            pulls_opened: count("opened"),
            pulls_merged: count("merged"),
            pulls_reviewed: count("reviewed"),
            issues_opened: count("issuesOpened"),
            issues_closed: count("issuesClosed"),
        };

        let computing = reply.status == StatusCode::ACCEPTED;
        let (weeks, contributors) = if computing || reply.status == StatusCode::NO_CONTENT {
            (Vec::new(), Vec::new())
        } else {
            let reply = checked(account, reply).map_err(|e| e.subject(repo.to_string()))?;
            weekly(&reply.json(), &login, from)
        };
        Ok(ContributorStats {
            repo: repo.to_string(),
            login,
            weeks_count,
            commits: weeks.iter().map(|w| w.commits).sum(),
            additions: weeks.iter().map(|w| w.additions).sum(),
            deletions: weeks.iter().map(|w| w.deletions).sum(),
            weeks,
            counts,
            contributors,
            computing,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_searches() {
        assert_eq!(search_date(0), "1970-01-01");
        assert_eq!(search_date(1_790_848_800), "2026-10-01");
        assert_eq!(search_date(951_782_400), "2000-02-29");
        let repo = RepoRef::parse("acme/api").unwrap();
        let q = count_queries(&repo, "zoe", "2026-09-01");
        assert_eq!(q[0].1, "is:pr repo:acme/api author:zoe created:>=2026-09-01");
        assert_eq!(
            q[2].1,
            "is:pr repo:acme/api reviewed-by:zoe -author:zoe updated:>=2026-09-01"
        );
    }

    #[test]
    fn weeks_of_the_period_and_people() {
        let body = json!([
            { "author": { "login": "Zoe", "avatar_url": "https://a/z" }, "total": 9,
              "weeks": [ { "w": 100, "a": 5, "d": 1, "c": 2 }, { "w": 700, "a": 10, "d": 3, "c": 4 },
                         { "w": 1300, "a": 0, "d": 0, "c": 0 } ] },
            { "author": { "login": "lea" }, "total": 1,
              "weeks": [ { "w": 700, "a": 1, "d": 0, "c": 1 } ] },
            { "author": null, "weeks": [] }
        ]);
        let (weeks, people) = weekly(&body, "zoe", 600);
        assert_eq!(weeks.iter().map(|w| w.week).collect::<Vec<_>>(), vec![700, 1300]);
        assert_eq!(
            weeks[0],
            WeekActivity {
                week: 700,
                commits: 4,
                additions: 10,
                deletions: 3
            }
        );
        assert_eq!(
            people.iter().map(|p| p.login.as_str()).collect::<Vec<_>>(),
            vec!["Zoe", "lea"]
        );
        assert_eq!(people[0].commits, 4);
        // Personne absente : aucune semaine.
        assert!(weekly(&body, "inconnu", 600).0.is_empty());
    }
}
