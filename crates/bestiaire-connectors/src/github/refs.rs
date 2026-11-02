//! Références GitHub dans un texte ou une adresse : `#42`, `GH-42`, `owner/repo#42`,
//! `owner/repo@sha`, empreinte seule, adresses d'issue, de PR, de commit, d'exécution et de
//! job Actions. Même lecture que `@bestiaire/connectors` (`parseGitHubReference`,
//! `gitHubReferenceFromUrl`) : modifier les deux ensemble.

use bestiaire_net::reqwest::Url;
use serde::{Deserialize, Serialize};

use super::pulls::is_sha;
use super::repos::RepoRef;

/// Référence reconnue. `repo` absent : le dépôt courant de l'application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GitHubRef {
    /// Issue ou PR (même numérotation ; `#42` ne dit pas laquelle).
    Issue {
        repo: Option<RepoRef>,
        number: u64,
    },
    /// Adresse `/pull/42` : forcément une PR.
    PullRequest {
        repo: Option<RepoRef>,
        number: u64,
    },
    Commit {
        repo: Option<RepoRef>,
        sha: String,
    },
    /// Exécution d'un workflow, et un de ses jobs.
    #[serde(rename_all = "camelCase")]
    Run {
        repo: Option<RepoRef>,
        run_id: u64,
        job_id: Option<u64>,
    },
}

fn number(text: &str) -> Option<u64> {
    (!text.is_empty() && text.len() <= 10 && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())?
        .filter(|n| *n > 0)
}

/// Référence écrite dans un texte (sans adresse).
pub fn parse_reference(input: &str) -> Option<GitHubRef> {
    let text = input.trim();
    if let Some(n) = text.strip_prefix('#').or_else(|| text.strip_prefix("GH-")) {
        return Some(GitHubRef::Issue {
            repo: None,
            number: number(n)?,
        });
    }
    if let Some((repo, n)) = text.split_once('#') {
        return Some(GitHubRef::Issue {
            repo: Some(RepoRef::parse(repo).ok()?),
            number: number(n)?,
        });
    }
    if let Some((repo, sha)) = text.split_once('@') {
        if !is_sha(sha) {
            return None;
        }
        return Some(GitHubRef::Commit {
            repo: Some(RepoRef::parse(repo).ok()?),
            sha: sha.to_ascii_lowercase(),
        });
    }
    is_sha(text).then(|| GitHubRef::Commit {
        repo: None,
        sha: text.to_ascii_lowercase(),
    })
}

/// Référence désignée par une adresse GitHub (l'hôte est vérifié par l'appelant) :
/// `/o/r/issues/42`, `/o/r/pull/42[/files…]`, `/o/r/commit/<sha>`,
/// `/o/r/pull/42/commits/<sha>`, `/o/r/actions/runs/7[/job/8]`.
pub fn reference_from_url(url: &Url) -> Option<GitHubRef> {
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    let [owner, name, kind, rest @ ..] = segments.as_slice() else {
        return None;
    };
    let repo = Some(RepoRef::new(owner, name).ok()?);
    match (*kind, rest) {
        ("issues", [n, ..]) => Some(GitHubRef::Issue {
            repo,
            number: number(n)?,
        }),
        ("pull", [_, "commits", sha, ..]) | ("commit", [sha, ..]) if is_sha(sha) => Some(GitHubRef::Commit {
            repo,
            sha: sha.to_ascii_lowercase(),
        }),
        ("pull", [n, ..]) => Some(GitHubRef::PullRequest {
            repo,
            number: number(n)?,
        }),
        ("actions", ["runs", run, rest @ ..]) => Some(GitHubRef::Run {
            repo,
            run_id: number(run)?,
            job_id: match rest {
                ["job", job, ..] => Some(number(job)?),
                _ => None,
            },
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(text: &str) -> Option<RepoRef> {
        Some(RepoRef::parse(text).unwrap())
    }

    #[test]
    fn references_ecrites() {
        assert_eq!(
            parse_reference("#42"),
            Some(GitHubRef::Issue { repo: None, number: 42 })
        );
        assert_eq!(
            parse_reference(" GH-7 "),
            Some(GitHubRef::Issue { repo: None, number: 7 })
        );
        assert_eq!(
            parse_reference("MrBiggleux/gitsune#51"),
            Some(GitHubRef::Issue {
                repo: repo("MrBiggleux/gitsune"),
                number: 51
            })
        );
        assert_eq!(
            parse_reference("o/r@AE9906A"),
            Some(GitHubRef::Commit {
                repo: repo("o/r"),
                sha: "ae9906a".into()
            })
        );
        assert_eq!(
            parse_reference("ae9906a"),
            Some(GitHubRef::Commit {
                repo: None,
                sha: "ae9906a".into()
            })
        );
        for bad in ["#", "#0", "#4x", "o#1", "o/r#", "abc", "o/r@xyz", "", "#99999999999"] {
            assert_eq!(parse_reference(bad), None, "{bad}");
        }
    }

    #[test]
    fn adresses() {
        let url = |u: &str| reference_from_url(&Url::parse(u).unwrap());
        assert_eq!(
            url("https://github.com/o/r/issues/42#issuecomment-1"),
            Some(GitHubRef::Issue {
                repo: repo("o/r"),
                number: 42
            })
        );
        assert_eq!(
            url("https://ghe.acme.fr/o/r/pull/7/files"),
            Some(GitHubRef::PullRequest {
                repo: repo("o/r"),
                number: 7
            })
        );
        let commit = Some(GitHubRef::Commit {
            repo: repo("o/r"),
            sha: "ae9906a".into(),
        });
        assert_eq!(url("https://github.com/o/r/commit/ae9906a"), commit);
        assert_eq!(url("https://github.com/o/r/pull/7/commits/ae9906a"), commit);
        assert_eq!(
            url("https://github.com/o/r/actions/runs/123/job/456"),
            Some(GitHubRef::Run {
                repo: repo("o/r"),
                run_id: 123,
                job_id: Some(456)
            })
        );
        assert_eq!(url("https://github.com/o/r/tree/main"), None);
        assert_eq!(url("https://github.com/o/r"), None);
        let value = serde_json::to_value(url("https://github.com/o/r/actions/runs/1")).unwrap();
        assert_eq!(value["kind"], "run");
        assert_eq!(value["runId"], 1);
        assert_eq!(value["repo"]["owner"], "o");
    }
}
