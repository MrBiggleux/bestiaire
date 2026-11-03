//! Format de stockage de Confluence (XHTML + balises `ac:` / `ri:`) → Markdown, en lecture
//! seule.
//!
//! Gardés : titres, paragraphes, gras, italique, barré, code, liens (adresses, pages par
//! titre, pièces jointes, espaces), listes et listes de tâches, citations, barres, tableaux
//! (en-tête en `th`), macros de code (`code`, `noformat`, langage gardé), panneaux (`info`,
//! `tip`, `note`, `warning`, `panel`, panneaux ADF de Cloud) en alertes GFM, `expand` (titre
//! en gras puis contenu), conteneurs de mise en page, `status` (en code), `jira` (la clé),
//! émoticônes, dates. Toute autre macro devient un repère opaque `` `{nom}` `` ; images en
//! pièce jointe : un lien vers le fichier (il demande d'être connecté). Mentions : `@nom`
//! quand la page le donne, sinon `@user` (aucune requête par utilisateur).

use super::html::{Node, parse};
use super::{AlertKind, Block, Inline, Item, flatten, placeholder, push_inline, render, tidy};

/// Adresses nécessaires aux liens d'une page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StorageLinks {
    /// Racine des pages web : `https://acme.atlassian.net/wiki`, `https://wiki.acme.fr`.
    pub web_base: String,
    /// Origine du site (`https://acme.atlassian.net`), pour les liens relatifs (`/wiki/…`).
    pub origin: String,
    /// Identifiant de la page (pièces jointes sans page précisée).
    pub page_id: String,
    /// Clé de l'espace de la page (liens vers une page du même espace), si connue.
    pub space_key: Option<String>,
}

/// Markdown du corps d'une page au format de stockage.
pub fn storage_to_markdown(storage: &str, links: &StorageLinks) -> String {
    render(&Reader { links }.blocks(&parse(storage)))
}

/// Macros de texte (dans une phrase), les autres sont des blocs.
const INLINE_MACROS: [&str; 5] = ["status", "jira", "anchor", "mathinline", "view-file"];
/// Macros qui ne font que regrouper du contenu : leur contenu seul.
const CONTAINERS: [&str; 10] = [
    "section",
    "column",
    "details",
    "excerpt",
    "div",
    "ui-tabs",
    "ui-tab",
    "ui-expand",
    "multiexcerpt",
    "multiexcerpt-macro",
];

struct Reader<'a> {
    links: &'a StorageLinks,
}

fn is_block(node: &Node) -> bool {
    match node.name() {
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "blockquote" | "pre" | "hr" | "table" | "div"
        | "section" | "article" | "header" | "footer" | "aside" | "dl" | "ac:task-list" | "ac:layout"
        | "ac:layout-section" | "ac:layout-cell" | "ac:adf-extension" | "ac:rich-text-body" | "tbody" | "thead" => true,
        "ac:structured-macro" | "ac:macro" => !INLINE_MACROS.contains(&macro_name(node).as_str()),
        _ => false,
    }
}

fn macro_name(node: &Node) -> String {
    node.attr("ac:name").unwrap_or_default().to_ascii_lowercase()
}

/// Paramètre d'une macro : `<ac:parameter ac:name="language">csharp</ac:parameter>`.
fn parameter(node: &Node, name: &str) -> Option<String> {
    node.children()
        .iter()
        .find(|c| c.name() == "ac:parameter" && c.attr("ac:name").is_some_and(|n| n.eq_ignore_ascii_case(name)))
        .map(|p| p.text().trim().to_owned())
        .filter(|t| !t.is_empty())
}

impl Reader<'_> {
    fn blocks(&self, nodes: &[Node]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut pending: Vec<Inline> = Vec::new();
        let flush = |pending: &mut Vec<Inline>, out: &mut Vec<Block>| {
            let inlines = tidy(std::mem::take(pending));
            if !inlines.is_empty() {
                out.push(Block::Paragraph(inlines));
            }
        };
        for node in nodes {
            if is_block(node) {
                flush(&mut pending, &mut out);
                self.block(node, &mut out);
            } else {
                self.inline(node, &mut pending);
            }
        }
        flush(&mut pending, &mut out);
        out
    }

    fn block(&self, node: &Node, out: &mut Vec<Block>) {
        let name = node.name();
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = name[1..].parse().unwrap_or(1);
                let text = tidy(flatten(self.blocks(node.children())));
                if !text.is_empty() {
                    out.push(Block::Heading(level, text));
                }
            }
            "ul" | "ol" => {
                let items = node
                    .children()
                    .iter()
                    .filter(|c| c.name() == "li")
                    .map(|li| Item {
                        checked: None,
                        blocks: self.blocks(li.children()),
                    })
                    .collect();
                out.push(Block::List {
                    ordered: name == "ol",
                    start: node.attr("start").and_then(|s| s.parse().ok()).unwrap_or(1),
                    items,
                });
            }
            "ac:task-list" => {
                let items = node
                    .children()
                    .iter()
                    .filter(|c| c.name() == "ac:task")
                    .map(|task| Item {
                        checked: Some(
                            task.child("ac:task-status")
                                .is_some_and(|s| s.text().trim() == "complete"),
                        ),
                        blocks: task
                            .child("ac:task-body")
                            .map(|b| self.blocks(b.children()))
                            .unwrap_or_default(),
                    })
                    .collect();
                out.push(Block::List {
                    ordered: false,
                    start: 1,
                    items,
                });
            }
            "blockquote" => out.push(Block::Quote(self.blocks(node.children()))),
            "pre" => out.push(Block::Code {
                lang: String::new(),
                text: node.text(),
            }),
            "hr" => out.push(Block::Rule),
            "table" => out.push(self.table(node)),
            "ac:structured-macro" | "ac:macro" => self.structured_macro(node, out),
            "ac:adf-extension" => self.adf_extension(node, out),
            _ => out.extend(self.blocks(node.children())),
        }
    }

    fn table(&self, node: &Node) -> Block {
        let mut rows: Vec<&Node> = Vec::new();
        fn collect<'n>(node: &'n Node, rows: &mut Vec<&'n Node>) {
            for child in node.children() {
                match child.name() {
                    "tr" => rows.push(child),
                    "thead" | "tbody" | "tfoot" => collect(child, rows),
                    _ => {}
                }
            }
        }
        collect(node, &mut rows);
        let cells = |row: &Node| -> Vec<Vec<Inline>> {
            row.children()
                .iter()
                .filter(|c| matches!(c.name(), "td" | "th"))
                .map(|cell| tidy(flatten(self.blocks(cell.children()))))
                .collect()
        };
        let header = rows.first().is_some_and(|row| {
            let mut cells = row
                .children()
                .iter()
                .filter(|c| matches!(c.name(), "td" | "th"))
                .peekable();
            cells.peek().is_some() && cells.all(|c| c.name() == "th")
        });
        let mut rows: Vec<Vec<Vec<Inline>>> = rows.into_iter().map(cells).collect();
        let head = (header && !rows.is_empty()).then(|| rows.remove(0));
        Block::Table { head, rows }
    }

    fn body(&self, node: &Node) -> Vec<Block> {
        node.child("ac:rich-text-body")
            .map(|b| self.blocks(b.children()))
            .unwrap_or_default()
    }

    fn structured_macro(&self, node: &Node, out: &mut Vec<Block>) {
        let name = macro_name(node);
        let title = || {
            parameter(node, "title")
                .map(|t| vec![Inline::Text(t)])
                .unwrap_or_default()
        };
        match name.as_str() {
            "code" | "noformat" | "code-block" | "mathblock" => {
                let text = node
                    .child("ac:plain-text-body")
                    .map(Node::text)
                    .unwrap_or_else(|| node.text());
                if let Some(title) = parameter(node, "title") {
                    out.push(Block::Paragraph(vec![Inline::Strong(vec![Inline::Text(title)])]));
                }
                out.push(Block::Code {
                    lang: parameter(node, "language").unwrap_or_default().to_ascii_lowercase(),
                    text: text.trim_matches('\n').to_owned(),
                });
            }
            "info" | "tip" | "note" | "warning" | "panel" | "success" | "error" => out.push(Block::Alert {
                kind: match name.as_str() {
                    "tip" | "success" => AlertKind::Tip,
                    "note" => AlertKind::Warning,
                    "warning" | "error" => AlertKind::Caution,
                    _ => AlertKind::Note,
                },
                title: title(),
                blocks: self.body(node),
            }),
            "expand" => {
                if let Some(title) = parameter(node, "title") {
                    out.push(Block::Paragraph(vec![Inline::Strong(vec![Inline::Text(title)])]));
                }
                out.extend(self.body(node));
            }
            name if CONTAINERS.contains(&name) => out.extend(self.body(node)),
            _ => {
                let mut inlines = Vec::new();
                self.inline_macro(node, &mut inlines);
                if !inlines.is_empty() {
                    out.push(Block::Paragraph(inlines));
                }
            }
        }
    }

    /// Extension ADF de Cloud dans le stockage : panneaux, sinon sa version de repli.
    fn adf_extension(&self, node: &Node, out: &mut Vec<Block>) {
        let adf = node.child("ac:adf-node");
        if let Some(adf) = adf
            && adf.attr("type") == Some("panel")
        {
            let kind = adf
                .children()
                .iter()
                .find(|c| c.name() == "ac:adf-attribute" && c.attr("key") == Some("panel-type"))
                .map(|c| c.text())
                .unwrap_or_default();
            let content = adf
                .child("ac:adf-content")
                .map(|c| self.blocks(c.children()))
                .unwrap_or_default();
            out.push(Block::Alert {
                kind: super::adf::panel_kind(kind.trim()),
                title: Vec::new(),
                blocks: content,
            });
            return;
        }
        match node.child("ac:adf-fallback") {
            Some(fallback) => out.extend(self.blocks(fallback.children())),
            None => out.push(Block::Paragraph(vec![placeholder(
                adf.and_then(|a| a.attr("type")).unwrap_or("extension"),
            )])),
        }
    }

    fn inline_macro(&self, node: &Node, out: &mut Vec<Inline>) {
        let name = macro_name(node);
        let inline = match name.as_str() {
            "status" => match parameter(node, "title") {
                Some(title) => Inline::Code(title),
                None => return,
            },
            "jira" => match parameter(node, "key") {
                Some(key) => Inline::Text(key),
                None => placeholder("jira"),
            },
            "anchor" => return,
            "mathinline" => Inline::Code(parameter(node, "body").unwrap_or_else(|| node.text())),
            "view-file" => match node.child("ac:parameter").and_then(|p| p.child("ri:attachment")) {
                Some(attachment) => self.attachment_link(attachment, None),
                None => placeholder(&name),
            },
            "" => placeholder("macro"),
            other => placeholder(other),
        };
        push_inline(out, inline);
    }

    fn inline(&self, node: &Node, out: &mut Vec<Inline>) {
        let children = |out: &mut Vec<Inline>| {
            for child in node.children() {
                self.inline(child, out);
            }
        };
        let nested = || {
            let mut inner = Vec::new();
            for child in node.children() {
                self.inline(child, &mut inner);
            }
            inner
        };
        let inline = match node {
            Node::Text(text) => Inline::Text(text.clone()),
            Node::Raw(text) => Inline::Text(text.clone()),
            Node::Element { name, .. } => match name.as_str() {
                "strong" | "b" => Inline::Strong(nested()),
                "em" | "i" | "cite" => Inline::Emph(nested()),
                "s" | "del" | "strike" => Inline::Strike(nested()),
                "code" | "tt" | "kbd" | "samp" | "var" => {
                    Inline::Code(node.text().split_whitespace().collect::<Vec<_>>().join(" "))
                }
                "br" => Inline::Break,
                "a" => Inline::Link {
                    href: self.absolute(node.attr("href").unwrap_or_default()),
                    children: nested(),
                },
                "ac:link" => self.link(node),
                "ac:image" => self.image(node),
                "ac:emoticon" => Inline::Text(emoticon(node)),
                "time" => Inline::Text(node.attr("datetime").unwrap_or_default().to_owned()),
                "ac:structured-macro" | "ac:macro" => {
                    if is_block(node) {
                        // Bloc dans un texte (cellule, titre) : aplati.
                        let mut blocks = Vec::new();
                        self.structured_macro(node, &mut blocks);
                        for inline in flatten(blocks) {
                            push_inline(out, inline);
                        }
                    } else {
                        self.inline_macro(node, out);
                    }
                    return;
                }
                "ac:placeholder" | "ac:parameter" | "ac:adf-fallback" | "script" | "style" => return,
                _ if name.starts_with("ri:") => return,
                _ if is_block(node) => {
                    for inline in flatten(self.blocks(std::slice::from_ref(node))) {
                        push_inline(out, inline);
                    }
                    return;
                }
                // `span`, `u`, `sub`, `sup`, `font`, `ac:inline-comment-marker`… : le contenu.
                _ => {
                    children(out);
                    return;
                }
            },
        };
        push_inline(out, inline);
    }

    /// Adresse relative au site (`/wiki/spaces/…`) rendue absolue.
    fn absolute(&self, href: &str) -> String {
        if href.starts_with('/') && !href.starts_with("//") {
            format!("{}{href}", self.links.origin)
        } else {
            href.to_owned()
        }
    }

    fn page_url(&self, space: Option<&str>, title: &str) -> Option<String> {
        let space = space.or(self.links.space_key.as_deref())?;
        Some(format!(
            "{}/display/{}/{}",
            self.links.web_base,
            encode(space),
            encode(title).replace("%20", "+")
        ))
    }

    fn attachment_url(&self, attachment: &Node) -> String {
        let filename = attachment.attr("ri:filename").unwrap_or_default();
        let page = attachment
            .child("ri:page")
            .and_then(|p| p.attr("ri:content-id"))
            .unwrap_or(&self.links.page_id);
        format!(
            "{}/download/attachments/{page}/{}",
            self.links.web_base,
            encode(filename)
        )
    }

    fn attachment_link(&self, attachment: &Node, text: Option<Vec<Inline>>) -> Inline {
        let filename = attachment.attr("ri:filename").unwrap_or_default();
        Inline::Link {
            href: self.attachment_url(attachment),
            children: text.unwrap_or_else(|| vec![Inline::Text(filename.to_owned())]),
        }
    }

    /// `<ac:link>` : page, pièce jointe, utilisateur, espace ou adresse, et son texte.
    fn link(&self, node: &Node) -> Inline {
        let body = node
            .child("ac:link-body")
            .map(|b| {
                let mut inner = Vec::new();
                for child in b.children() {
                    self.inline(child, &mut inner);
                }
                inner
            })
            .or_else(|| {
                node.child("ac:plain-text-link-body")
                    .map(|b| vec![Inline::Text(b.text())])
            })
            .filter(|b| !super::inline_text(b).trim().is_empty());
        let anchor = node
            .attr("ac:anchor")
            .map(|a| format!("#{}", encode(a)))
            .unwrap_or_default();
        let target = node.children().iter().find(|c| c.name().starts_with("ri:"));
        match target.map(|t| (t.name(), t)) {
            Some(("ri:page", page)) => {
                let title = page.attr("ri:content-title").unwrap_or_default();
                let text = body.unwrap_or_else(|| vec![Inline::Text(title.to_owned())]);
                match self.page_url(page.attr("ri:space-key"), title) {
                    Some(url) => Inline::Link {
                        href: format!("{url}{anchor}"),
                        children: text,
                    },
                    None => plain(text),
                }
            }
            Some(("ri:blog-post", post)) => match body {
                Some(body) => plain(body),
                None => Inline::Text(post.attr("ri:content-title").unwrap_or_default().to_owned()),
            },
            Some(("ri:attachment", attachment)) => self.attachment_link(attachment, body),
            Some(("ri:user", user)) => match body {
                Some(body) => {
                    let text = super::inline_text(&body);
                    Inline::Text(format!("@{}", text.trim().trim_start_matches('@')))
                }
                None => Inline::Text(format!("@{}", user.attr("ri:username").unwrap_or("user"))),
            },
            Some(("ri:space", space)) => {
                let key = space.attr("ri:space-key").unwrap_or_default();
                Inline::Link {
                    href: format!("{}/display/{}", self.links.web_base, encode(key)),
                    children: body.unwrap_or_else(|| vec![Inline::Text(key.to_owned())]),
                }
            }
            Some(("ri:url", url)) => {
                let href = url.attr("ri:value").unwrap_or_default().to_owned();
                Inline::Link {
                    children: body.unwrap_or_else(|| vec![Inline::Text(href.clone())]),
                    href,
                }
            }
            _ => match body {
                Some(body) if !anchor.is_empty() => Inline::Link {
                    href: anchor,
                    children: body,
                },
                Some(body) => plain(body),
                None => Inline::Text(String::new()),
            },
        }
    }

    /// Image : adresse externe affichée, pièce jointe en lien (elle demande d'être connecté).
    fn image(&self, node: &Node) -> Inline {
        let alt = node
            .attr("ac:alt")
            .or_else(|| node.attr("ac:title"))
            .unwrap_or_default();
        if let Some(url) = node.child("ri:url").and_then(|u| u.attr("ri:value")) {
            return Inline::Image {
                src: url.to_owned(),
                alt: alt.to_owned(),
            };
        }
        match node.child("ri:attachment") {
            Some(attachment) => {
                let text = (!alt.is_empty()).then(|| vec![Inline::Text(alt.to_owned())]);
                self.attachment_link(attachment, text)
            }
            None => placeholder("image"),
        }
    }
}

/// Texte d'un lien sans destination connue : le texte seul, sans mise en forme.
fn plain(text: Vec<Inline>) -> Inline {
    Inline::Text(super::inline_text(&text))
}

/// Émoticône de Confluence : l'émoji de repli s'il est donné, sinon celui du nom.
fn emoticon(node: &Node) -> String {
    if let Some(fallback) = node.attr("ac:emoji-fallback").filter(|f| !f.is_empty()) {
        return fallback.to_owned();
    }
    let name = node.attr("ac:name").unwrap_or_default();
    match name {
        "smile" => "🙂",
        "sad" => "🙁",
        "cheeky" => "😛",
        "laugh" => "😀",
        "wink" => "😉",
        "thumbs-up" => "👍",
        "thumbs-down" => "👎",
        "information" => "ℹ️",
        "tick" => "✅",
        "cross" => "❌",
        "warning" => "⚠️",
        "plus" => "➕",
        "minus" => "➖",
        "question" => "❓",
        "light-on" | "light-off" => "💡",
        "yellow-star" | "red-star" | "green-star" | "blue-star" => "⭐",
        "heart" => "❤️",
        "broken-heart" => "💔",
        _ => return format!(":{name}:"),
    }
    .to_owned()
}

/// Encodage d'un segment d'adresse (titre de page, nom de fichier).
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links() -> StorageLinks {
        StorageLinks {
            web_base: "https://acme.atlassian.net/wiki".into(),
            origin: "https://acme.atlassian.net".into(),
            page_id: "98765".into(),
            space_key: Some("DOC".into()),
        }
    }

    #[test]
    fn page_complete() {
        let storage = r#"<h1>Déploiement</h1>
<p>Lancer <code>deploy.ps1</code> sur <strong>chaque</strong> serveur&nbsp;: voir <a href="/wiki/spaces/OPS/pages/1">la procédure</a>, <ac:link><ri:page ri:content-title="Accès aux serveurs" /></ac:link> et <ac:link><ri:page ri:space-key="SEC" ri:content-title="Règles" /><ac:plain-text-link-body><![CDATA[les règles]]></ac:plain-text-link-body></ac:link>.<br/>Statut : <ac:structured-macro ac:name="status" ac:schema-version="1"><ac:parameter ac:name="colour">Green</ac:parameter><ac:parameter ac:name="title">PRÊT</ac:parameter></ac:structured-macro> <ac:emoticon ac:name="tick" /> pour <ac:link><ri:user ri:account-id="5b10" /></ac:link></p>
<ac:structured-macro ac:name="info" ac:schema-version="1"><ac:parameter ac:name="title">Avant de commencer</ac:parameter><ac:rich-text-body><p>Prévenir l'astreinte.</p></ac:rich-text-body></ac:structured-macro>
<ac:structured-macro ac:name="code" ac:schema-version="1"><ac:parameter ac:name="language">powershell</ac:parameter><ac:plain-text-body><![CDATA[./deploy.ps1 -Env prod
Write-Host "ok"]]></ac:plain-text-body></ac:structured-macro>
<ul><li><p>vérifier</p><ul><li>les journaux</li></ul></li><li>redémarrer</li></ul>
<ac:task-list><ac:task><ac:task-id>1</ac:task-id><ac:task-status>complete</ac:task-status><ac:task-body>sauvegarde</ac:task-body></ac:task><ac:task><ac:task-id>2</ac:task-id><ac:task-status>incomplete</ac:task-status><ac:task-body>mise à jour</ac:task-body></ac:task></ac:task-list>
<table><tbody><tr><th>Serveur</th><th>Rôle</th></tr><tr><td><p>web-01</p></td><td>Front | API</td></tr></tbody></table>
<ac:structured-macro ac:name="toc" ac:schema-version="1" />
<ac:image ac:alt="schéma"><ri:attachment ri:filename="schéma réseau.png" /></ac:image>
<ac:adf-extension><ac:adf-node type="panel"><ac:adf-attribute key="panel-type">success</ac:adf-attribute><ac:adf-content><p>Terminé</p></ac:adf-content></ac:adf-node><ac:adf-fallback><div>Terminé</div></ac:adf-fallback></ac:adf-extension>"#;
        assert_eq!(
            storage_to_markdown(storage, &links()),
            "# Déploiement\n\n\
             Lancer `deploy.ps1` sur **chaque** serveur : voir [la procédure](https://acme.atlassian.net/wiki/spaces/OPS/pages/1), \
             [Accès aux serveurs](https://acme.atlassian.net/wiki/display/DOC/Acc%C3%A8s+aux+serveurs) et \
             [les règles](https://acme.atlassian.net/wiki/display/SEC/R%C3%A8gles).\\\n\
             Statut : `PRÊT` ✅ pour @user\n\n\
             > [!NOTE]\n> **Avant de commencer**\n>\n> Prévenir l'astreinte.\n\n\
             ```powershell\n./deploy.ps1 -Env prod\nWrite-Host \"ok\"\n```\n\n\
             - vérifier\n  - les journaux\n- redémarrer\n\n\
             - [x] sauvegarde\n- [ ] mise à jour\n\n\
             | Serveur | Rôle |\n| --- | --- |\n| web-01 | Front \\| API |\n\n\
             `{toc}`\n\n\
             [schéma](https://acme.atlassian.net/wiki/download/attachments/98765/sch%C3%A9ma%20r%C3%A9seau.png)\n\n\
             > [!TIP]\n> Terminé"
        );
    }

    #[test]
    fn auto_heberge_et_cas_limites() {
        let links = StorageLinks {
            web_base: "https://wiki.acme.fr".into(),
            origin: "https://wiki.acme.fr".into(),
            page_id: "42".into(),
            space_key: None,
        };
        let storage = "<p><ac:link><ri:page ri:content-title=\"Sans espace\" /></ac:link> et <ac:link><ri:user ri:username=\"lea\" /></ac:link></p>\
            <ac:structured-macro ac:name=\"note\"><ac:rich-text-body><p>Attention</p></ac:rich-text-body></ac:structured-macro>\
            <ac:structured-macro ac:name=\"expand\"><ac:parameter ac:name=\"title\">Détails</ac:parameter><ac:rich-text-body><p>caché</p></ac:rich-text-body></ac:structured-macro>\
            <ac:structured-macro ac:name=\"jira\"><ac:parameter ac:name=\"key\">OPS-7</ac:parameter></ac:structured-macro>\
            <pre>  brut\n  texte</pre><p>   </p><p>fin <span>non fermé";
        assert_eq!(
            storage_to_markdown(storage, &links),
            "Sans espace et @lea\n\n> [!WARNING]\n> Attention\n\n**Détails**\n\ncaché\n\nOPS-7\n\n```\n  brut\n  texte\n```\n\nfin non fermé"
        );
        assert_eq!(storage_to_markdown("", &links), "");
    }
}
