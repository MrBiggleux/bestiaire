//! Ticket Jira simplifié, identique pour Cloud et auto-hébergé (API REST v2).

use serde::Serialize;
use serde_json::Value;

use super::config::JiraSite;

/// Champs demandés à Jira : tout ce qu'affiche la carte, rien de plus.
pub const ISSUE_FIELDS: &str =
    "summary,status,issuetype,priority,assignee,reporter,created,updated,duedate,resolution,labels,project,description";
pub const SEARCH_FIELDS: &str = "summary,status,issuetype,priority,assignee,updated";
/// Listes et tableaux : les colonnes affichables, sans la description.
pub const LIST_FIELDS: &str = "summary,status,issuetype,priority,assignee,updated,duedate,labels,project";

const DESCRIPTION_LENGTH: usize = 280;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Named {
    pub name: String,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub name: String,
    /// `new` (à faire), `indeterminate` (en cours) ou `done` (terminé) : sert à la couleur.
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraIssue {
    pub key: String,
    pub site_id: String,
    pub site_name: String,
    /// Adresse du ticket dans Jira (`…/browse/KEY`).
    pub url: String,
    pub summary: String,
    pub status: Option<Status>,
    pub issue_type: Option<Named>,
    pub priority: Option<Named>,
    pub assignee: Option<Person>,
    pub reporter: Option<Person>,
    pub project: Option<String>,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub due_date: Option<String>,
    pub resolution: Option<String>,
    pub labels: Vec<String>,
    /// Début de la description, sans balisage.
    pub description: Option<String>,
}

pub(super) fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn named(value: &Value) -> Option<Named> {
    Some(Named {
        name: text(&value["name"])?,
        icon_url: text(&value["iconUrl"]),
    })
}

pub(super) fn person(value: &Value) -> Option<Person> {
    Some(Person {
        name: text(&value["displayName"]).or_else(|| text(&value["name"]))?,
        avatar_url: text(&value["avatarUrls"]["48x48"]),
    })
}

impl JiraIssue {
    /// Construit un ticket à partir de la réponse JSON de Jira (`/issue/KEY` ou résultat de recherche).
    pub fn from_json(json: &Value, site: &JiraSite) -> Option<JiraIssue> {
        let key = text(&json["key"])?;
        let fields = &json["fields"];
        Some(JiraIssue {
            url: format!("{}/browse/{key}", site.base_url),
            site_id: site.id.clone(),
            site_name: site.name.clone(),
            summary: text(&fields["summary"]).unwrap_or_default(),
            status: text(&fields["status"]["name"]).map(|name| Status {
                name,
                category: text(&fields["status"]["statusCategory"]["key"]).unwrap_or_else(|| "new".into()),
            }),
            issue_type: named(&fields["issuetype"]),
            priority: named(&fields["priority"]),
            assignee: person(&fields["assignee"]),
            reporter: person(&fields["reporter"]),
            project: text(&fields["project"]["name"]),
            created: text(&fields["created"]),
            updated: text(&fields["updated"]),
            due_date: text(&fields["duedate"]),
            resolution: text(&fields["resolution"]["name"]),
            labels: fields["labels"]
                .as_array()
                .map(|labels| labels.iter().filter_map(text).collect())
                .unwrap_or_default(),
            // Balisage wiki (API v2) ou ADF (API v3 de Cloud, détail d'un ticket).
            description: match &fields["description"] {
                Value::String(wiki) => Some(plain_text(wiki)),
                adf @ Value::Object(_) => Some(shorten(crate::markup::adf_plain_text(adf))),
                _ => None,
            }
            .filter(|d| !d.is_empty()),
            key,
        })
    }
}

/// Retire l'essentiel du balisage wiki de Jira et tronque : `h2. Titre`, `{code}`, `*gras*`,
/// `[texte|lien]`, `!image.png!`… deviennent du texte simple.
pub fn plain_text(markup: &str) -> String {
    let mut out = String::with_capacity(markup.len());
    let mut chars = markup.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Macros {code}, {quote}, {color:red}… : supprimées, leur contenu est gardé.
            '{' => {
                for next in chars.by_ref() {
                    if next == '}' {
                        break;
                    }
                }
                out.push(' ');
            }
            // [texte|adresse] → texte ; [adresse] → adresse.
            '[' => {
                let inner: String = chars.by_ref().take_while(|&n| n != ']').collect();
                out.push_str(inner.split('|').next().unwrap_or_default());
            }
            // Images et pièces jointes : !capture.png!
            '!' if chars.peek().is_some_and(|n| !n.is_whitespace()) => {
                let inner: String = chars.by_ref().take_while(|&n| n != '!').collect();
                if inner.contains(' ') {
                    out.push('!');
                    out.push_str(&inner);
                }
            }
            '*' | '_' | '+' | '^' | '~' | '|' => out.push(' '),
            _ => out.push(c),
        }
    }
    let words: Vec<&str> = out
        .lines()
        // Titres et listes : « h1. », « # », « - », « * » en début de ligne.
        .map(|line| {
            let line = line.trim_start();
            match line.split_once(". ") {
                Some((prefix, rest)) if prefix.len() == 2 && prefix.starts_with('h') => rest,
                _ => line.trim_start_matches(['#', '-']),
            }
        })
        .flat_map(str::split_whitespace)
        .collect();
    shorten(words.join(" "))
}

/// Coupe un aperçu trop long sur un mot, avec une ellipse.
fn shorten(joined: String) -> String {
    if joined.chars().count() <= DESCRIPTION_LENGTH {
        return joined;
    }
    let cut: String = joined.chars().take(DESCRIPTION_LENGTH).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}…", cut.trim_end_matches([',', ';', ':', '.']))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlassian::Deployment;
    use crate::jira::config::JiraAuth;
    use serde_json::json;

    fn site() -> JiraSite {
        JiraSite {
            id: "apache".into(),
            name: "Apache".into(),
            base_url: "https://issues.apache.org/jira".into(),
            deployment: Deployment::Server,
            auth: JiraAuth::None,
            default_project: None,
            local_network: false,
        }
    }

    #[test]
    fn normalizes_an_issue() {
        let json = json!({
            "key": "HADOOP-1",
            "fields": {
                "summary": "initial import of code from Nutch",
                "status": { "name": "Closed", "statusCategory": { "key": "done" } },
                "issuetype": { "name": "Task", "iconUrl": "https://x/task.png" },
                "priority": { "name": "Major" },
                "assignee": { "displayName": "Doug Cutting", "avatarUrls": { "48x48": "https://x/doug.png" } },
                "reporter": null,
                "labels": ["import", ""],
                "description": "h2. Contexte\nVoir *le code* dans [Nutch|https://nutch.apache.org].\n{code}let x = 1;{code}"
            }
        });
        let issue = JiraIssue::from_json(&json, &site()).unwrap();
        assert_eq!(issue.url, "https://issues.apache.org/jira/browse/HADOOP-1");
        assert_eq!(issue.status.unwrap().category, "done");
        assert_eq!(
            issue.assignee.unwrap().avatar_url.as_deref(),
            Some("https://x/doug.png")
        );
        assert_eq!(issue.reporter, None);
        assert_eq!(issue.labels, vec!["import"]);
        assert_eq!(
            issue.description.as_deref(),
            Some("Contexte Voir le code dans Nutch. let x = 1;")
        );
        assert!(JiraIssue::from_json(&json!({ "fields": {} }), &site()).is_none());
    }

    #[test]
    fn long_descriptions_are_cut_on_a_word() {
        let long = "mot ".repeat(200);
        let cut = plain_text(&long);
        assert!(cut.ends_with("mot…"));
        assert!(cut.chars().count() <= DESCRIPTION_LENGTH + 1);
    }
}
