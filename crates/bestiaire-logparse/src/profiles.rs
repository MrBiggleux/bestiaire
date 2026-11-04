//! Profils intégrés :
//! - [`builtin_profiles`] : journaux (formats de Loginu), dans l'ordre de détection (à score
//!   égal, le premier l'emporte) ;
//! - [`build_profiles`] : sorties d'outils de build (`dotnet build` / MSBuild, `tsc`, npm et
//!   Angular CLI, gcc tel que le lance arduino-cli), une ligne par évènement comme dans un terminal, emplacements
//!   `fichier`, `line`, `column` et niveaux repérés. Choisis selon la tâche lancée (elles se
//!   ressemblent trop pour être détectées), et lus avec [`crate::LineDecoder::with_ansi`].
//!
//! Source unique des motifs : les interfaces lisent leur copie générée (`builtin.json` de
//! `@bestiaire/log-render`, voir [`builtin_json`]) au lieu de les recopier.

use serde::Serialize;

use crate::parser::{CustomColumn, FormatKind, ParserConfig, RAW_SOURCE};

/// Identifiant du profil « texte brut » : repli quand aucun format ne convient.
pub const RAW_PROFILE_ID: &str = "raw";

/// Profil intégré : identifiant (nom traduit par l'interface), configuration et exemple de
/// ligne (essai du motif dans les réglages).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinProfile {
    pub id: String,
    #[serde(flatten)]
    pub parser: ParserConfig,
    pub sample: String,
}

impl BuiltinProfile {
    fn new(id: &str, format: FormatKind, pattern: &str, multiline: bool) -> Self {
        Self {
            id: id.to_owned(),
            parser: ParserConfig {
                format,
                pattern: pattern.to_owned(),
                multiline,
                ..Default::default()
            },
            sample: String::new(),
        }
    }

    fn column(mut self, name: &str, source: &str, pattern: &str) -> Self {
        self.parser.custom_columns.push(CustomColumn {
            name: name.to_owned(),
            source: source.to_owned(),
            pattern: pattern.to_owned(),
        });
        self
    }

    fn default_level(mut self, level: &str) -> Self {
        level.clone_into(&mut self.parser.default_level);
        self
    }

    fn sample(mut self, sample: &str) -> Self {
        sample.clone_into(&mut self.sample);
        self
    }
}

/// Format découpé ligne à ligne par une regex.
fn regex(id: &str, pattern: &str, multiline: bool) -> BuiltinProfile {
    BuiltinProfile::new(id, FormatKind::Regex, pattern, multiline)
}

/// Format décodé par le moteur (JSON, W3C, syslog…).
fn decoded(id: &str, format: FormatKind) -> BuiltinProfile {
    BuiltinProfile::new(id, format, "", false)
}

/// Champ `ExceptionManager.<clé>: valeur` des journaux d'exceptions.
fn exception_field(key: &str) -> String {
    format!(r"ExceptionManager\.{key}: (?<value>[^\n]*)")
}

/// Profils intégrés, dans l'ordre de détection.
pub fn builtin_profiles() -> Vec<BuiltinProfile> {
    vec![
        decoded("log4j-xml", FormatKind::Log4jXml)
        .sample("<log4j:event logger=\"My.App\" timestamp=\"1718536800000\" level=\"INFO\" thread=\"1\">…"),
        decoded("iis", FormatKind::W3c)
        .sample("#Fields: date time s-ip cs-method cs-uri-stem sc-status time-taken"),
        decoded("json", FormatKind::Json)
        .sample("{\"@t\":\"2026-10-19T09:41:02.123Z\",\"@mt\":\"Commande {OrderId} créée\",\"OrderId\":4242}"),
        regex("exception-management", r#"^-{3,} Exception Log Entry -{3,}\s*$"#, true)
        .default_level("ERROR")
        .column("timestamp", RAW_SOURCE, &exception_field("TimeStamp"))
        .column("message", RAW_SOURCE, r#"Entry -+[^\n]*\n(?<value>[^\n]*)"#)
        .column("exceptionType", RAW_SOURCE, r#"Exception Type: (?<value>[^\n]*)"#)
        .column("machine", RAW_SOURCE, &exception_field("MachineName"))
        .column("appDomain", RAW_SOURCE, &exception_field("AppDomainName"))
        .column("identity", RAW_SOURCE, &exception_field("ThreadIdentity"))
        .sample("------- Exception Log Entry ------- "),
        // Spring Boot (logback par défaut) : `--- [application] [thread] logger : message`. Avant le
        // format générique, qui reconnaîtrait aussi ces lignes (moins bien découpées).
        regex("spring-boot", r#"^(?<timestamp>\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}[.,]\d{3}(?:Z|[+-]\d{2}:?\d{2})?)\s+(?<level>TRACE|DEBUG|INFO|WARN|ERROR|FATAL)\s+(?<pid>\d+) --- (?:\[(?<application>[^\]]*)\] )?\[\s*(?<thread>[^\]]*)\] (?<logger>\S+)\s*: (?<message>.*)$"#, true)
        .sample("2026-10-19T09:41:02.118+02:00  WARN 2211 --- [commandes] [nio-8080-exec-3] c.a.commandes.web.CommandeController     : Requête lente"),
        regex("generic", r#"^(?<timestamp>\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:Z|[+-]\d{2}:?\d{2})?)\s+\[?(?<level>TRACE|DEBUG|INFO|WARN(?:ING)?|ERROR|FATAL|CRITICAL)\]?\s+(?:\[(?<thread>[^\]]+)\]\s+)?(?:(?<logger>[\w.$:-]+)\s+-\s+)?(?<message>.*)$"#, true)
        .column("user", RAW_SOURCE, r#"user=(?<value>\w+)"#)
        .sample("2026-10-19 09:41:02.123 INFO  [worker-3] com.acme.orders.OrderService - Commande 4242 créée pour user=alice en 42ms"),
        regex("serilog", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d+ [+-]\d{2}:\d{2}) \[(?<level>VRB|DBG|INF|WRN|ERR|FTL)\] (?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:02.123 +02:00 [INF] Application démarrée en 1240 ms"),
        // Console de Serilog (`WriteTo.Console()`, modèle par défaut `[{Timestamp:HH:mm:ss}
        // {Level:u3}] {Message:lj}`), avec le `SourceContext` éventuel avant le message
        // (`{SourceContext}: `, un nom qualifié) ; exceptions sur les lignes suivantes.
        regex("serilog-console", r#"^\[(?<timestamp>\d{2}:\d{2}:\d{2}(?:[.,]\d+)?) (?<level>VRB|DBG|INF|WRN|ERR|FTL)\] (?:(?<logger>[A-Za-z_][\w`]*(?:\.[A-Za-z_][\w`]*)+): )?(?<message>.*)$"#, true)
        .sample("[09:41:02 INF] Contoso.Shop.Api.OrdersController: Commande 4242 créée"),
        regex("nlog", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d+)\|(?<level>\w+)\|(?<logger>[^|]*)\|(?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:02.1234|WARN|Acme.Orders.OrderService|Stock faible pour 42"),
        // log4net (PatternLayout courant : `%date [%thread] %-5level %logger [%property{NDC}] -
        // %message`), et logback avec la date : le thread est avant le niveau.
        regex("log4net", r#"^(?<timestamp>\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}[,.]\d{3}) \[(?<thread>[^\]]+)\] (?<level>[A-Z]+) +(?<logger>\S+)(?: \[[^\]]*\]| \(null\))? - (?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:02,123 [12] INFO  Acme.Orders.OrderService [(null)] - Commande 4242 créée"),
        // Console ASP.NET Core (`AddSimpleConsole`) : `info: Catégorie[EventId]`, puis le message
        // sur les lignes suivantes, en retrait (ou sur la même ligne avec `SingleLine`). Les
        // portées (`IncludeScopes`) sont des lignes `=> …` avant le message.
        regex("aspnetcore", r#"^(?:(?<timestamp>\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:Z|[+-]\d{2}:?\d{2})?)\s+)?(?<level>trce|dbug|info|warn|fail|crit): (?<logger>[^\s\[]+)\[(?<eventId>\d+)\]"#, true)
        .column("scope", RAW_SOURCE, r#"\n[ \t]+=> (?<value>[^\r\n]*)"#)
        .column("message", RAW_SOURCE, r#"^[^\n]*?\[\d+\](?:\r?\n[ \t]+=> [^\n]*)*(?:[ \t]+|\r?\n[ \t]+)(?<value>[\s\S]*?)\s*$"#)
        .sample("info: Microsoft.Hosting.Lifetime[14]\n      Now listening on: http://localhost:5000"),
        // Console `systemd` de .NET (`AddSystemdConsole`) : priorité syslog `<6>` en tête, puis
        // `Catégorie[EventId]` et le message sur la même ligne (exceptions comprises) ; portées
        // (`IncludeScopes`) `=> …` avant le message.
        regex("aspnetcore-systemd", r#"^(?<level><[0-7]>)(?:(?<timestamp>\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:Z|[+-]\d{2}:?\d{2})?)\s+)?(?<logger>[^\s\[]+)\[(?<eventId>\d+)\] ?(?<message>.*)$"#, false)
        .sample("<6>Microsoft.Hosting.Lifetime[14] Now listening on: http://localhost:5000"),
        // ERRORLOG de SQL Server (UTF-16, lu grâce à son BOM) : date au centième, processus
        // (spid, Logon, Backup, Server…), message. Pas de niveau : ERROR pour les lignes
        // « Error: N, Severity: S » de gravité 11 et plus, INFO sinon.
        regex("sqlserver", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{2}) (?<process>\S+)\s+(?<message>.*)$"#, true)
        .default_level("INFO")
        .column("level", "message", r#"^(?<value>Error): \d+, Severity: (?:1[1-9]|2\d)\b"#)
        .column("errorNumber", "message", r#"^Error: (?<value>\d+),"#)
        .column("severity", "message", r#"Severity: (?<value>\d+)"#)
        .sample("2026-10-19 08:12:44.31 Logon       Error: 18456, Severity: 14, State: 8."),
        // Journal d'erreurs de Nginx : `date [niveau] pid#tid: *connexion message`.
        regex("nginx-error", r#"^(?<timestamp>\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}) \[(?<level>\w+)\] (?<pid>\d+)#(?<tid>\d+): (?:\*(?<connection>\d+) )?(?<message>.*)$"#, false)
        .sample("2026/10/19 09:41:03 [error] 2212#2212: *21 connect() failed (111: Connection refused) while connecting to upstream"),
        // Journal d'erreurs d'Apache 2.2 et 2.4 : `[date ctime] [module:niveau] [pid …] [client …]`.
        regex("apache-error", r#"^\[(?<timestamp>\w{3} \w{3} \d{2} \d{2}:\d{2}:\d{2}(?:\.\d+)? \d{4})\] \[(?:(?<module>[\w-]+):)?(?<level>\w+)\] (?:\[pid (?<pid>\d+)(?::tid \d+)?\] )?(?:\[client (?<client>[^\]]+)\] )?(?<message>.*)$"#, true)
        .sample("[Mon Oct 19 09:41:02.118000 2026] [proxy:warn] [pid 1410:tid 140230] [client 10.0.0.15:52114] AH01144: No protocol handler"),
        // PostgreSQL (`log_line_prefix = '%m [%p] '`, avec `%q%u@%d` facultatif). DETAIL, HINT,
        // STATEMENT et CONTEXT ne sont pas des niveaux : rattachés à l'évènement qu'ils précisent.
        regex("postgresql", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}(?:\.\d+)?(?: [A-Z]{2,5}| [+-]\d{2}(?::?\d{2})?)?) \[(?<pid>\d+)\](?: (?<user>[^@\s]*)@(?<database>\S*))? (?<level>DEBUG[1-5]|LOG|INFO|NOTICE|WARNING|ERROR|FATAL|PANIC):  (?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:03.502 CEST [1531] app@boutique ERROR:  duplicate key value violates unique constraint"),
        // MySQL 8 : `horodatage thread [niveau] [MY-code] [sous-système] message`.
        regex("mysql", r#"^(?<timestamp>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})) (?<thread>\d+) \[(?<level>\w+)\] \[(?<code>MY-\d+)\] \[(?<subsystem>\w+)\] (?<message>.*)$"#, true)
        .sample("2026-10-19T07:41:01.250000Z 0 [Warning] [MY-010068] [Server] CA certificate ca.pem is self signed."),
        // Python `logging` : `%(asctime)s - %(name)s - %(levelname)s - %(message)s` (tracebacks
        // rattachés), puis le format de `basicConfig` sans date : `NIVEAU:logger:message`.
        regex("python", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2},\d{3}) - (?<logger>\S+) - (?<level>DEBUG|INFO|WARNING|ERROR|CRITICAL) - (?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:02,118 - exporteur.collecte - WARNING - Cible lente : srv-db-01"),
        regex("python-basic", r#"^(?<level>DEBUG|INFO|WARNING|ERROR|CRITICAL):(?<logger>[^:\s]+):(?<message>.*)$"#, true)
        .sample("WARNING:purge.fichiers:12 fichiers verrouillés ignorés"),
        // CBS.log et DISM.log (maintenance et mises à jour de Windows).
        regex("cbs", r#"^(?<timestamp>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}), (?<level>\w+)\s+(?<component>\S+)\s+(?<message>.*)$"#, true)
        .sample("2026-10-19 09:41:05, Error                 CBS    Failed to resolve package [HRESULT = 0x800f081f - CBS_E_SOURCE_MISSING]"),
        regex("access", r#"^(?<ip>\S+) \S+ (?<user>\S+) \[(?<timestamp>[^\]]+)\] "(?<method>\S+) (?<path>\S+)[^"]*" (?<status>\d{3}) (?<bytes>\S+)(?: "(?<referer>[^"]*)" "(?<agent>[^"]*)")?"#, false)
        .sample("192.168.1.20 - - [19/Oct/2026:09:41:02 +0200] \"GET /api/orders HTTP/1.1\" 200 5123 \"-\" \"Mozilla/5.0\""),
        // `journalctl -o short-iso` (et `short-iso-precise`), et le format de fichier de rsyslog
        // à horodatage ISO (`RSYSLOG_FileFormat`) : `date hôte programme[pid]: message`. Les lignes
        // de suite d'un message sont en retrait ; les marqueurs `-- Boot … --` sont des évènements.
        // journalctl n'écrit pas le niveau : il est lu en tête du message quand il y figure
        // (`fail: …` de la console .NET, `[ERROR] …`).
        regex("journalctl-short", r#"^(?:(?<timestamp>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:Z|[+-]\d{2}:?\d{2})) (?<host>\S+) (?<process>[^:\[]+?)(?:\[(?<pid>\d+)\])?: |-- )(?<message>.*)$"#, true)
        .column("level", "message", r#"^\[?(?<value>TRACE|DEBUG|INFO|NOTICE|WARN|WARNING|ERROR|FATAL|CRITICAL|trace|debug|info|notice|warn|warning|error|fatal|critical|trce|dbug|fail|crit)\b"#)
        .sample("2026-10-19T09:41:02+0200 srv-01 sshd[1234]: Accepted publickey for admin"),
        regex("syslog", r#"^(?<timestamp>\w{3}\s+\d+ \d{2}:\d{2}:\d{2}) (?<host>\S+) (?<process>[^:\[]+)(?:\[(?<pid>\d+)\])?: (?<message>.*)$"#, false)
        .sample("Oct 19 09:41:02 srv-01 sshd[1234]: Accepted publickey for admin"),
        // Syslog RFC 5424 : décodé par le moteur (priorité → niveau et facility, données
        // structurées → colonnes `id:param`).
        decoded("syslog5424", FormatKind::Syslog5424)
        .sample("<165>1 2026-10-19T09:41:02.003+02:00 srv-01 commandes 3120 HTTP [requete@32473 traceId=\"9a8b\"] Commande lue"),
        // Export du journal systemd (`journalctl -o export`) : décodé par le moteur, en octets
        // (champs binaires). Avant logfmt, dont les lignes `NOM=valeur` ressemblent aux siennes.
        decoded("journald-export", FormatKind::JournalExport)
        .sample("__REALTIME_TIMESTAMP=1792395661250021"),
        // Profils CPU (speedscope, Chrome trace, `.cpuprofile`) : convertis par le moteur en
        // piles échantillonnées, pour le panneau Profil.
        decoded("cpu-profile", FormatKind::CpuProfile)
        .sample("{\"$schema\":\"https://www.speedscope.app/file-format-schema.json\", …}"),
        // Traces réseau des navigateurs (HAR, onglet Réseau des DevTools) : converties par le
        // moteur, une requête par évènement (durée, statut, en-têtes, corps).
        decoded("har", FormatKind::Har)
        .sample("{\"log\":{\"version\":\"1.2\",\"creator\":{\"name\":\"WebInspector\"},\"entries\":[…]}}"),
        // logfmt et Kubernetes CRI : décodés par le moteur. Le contenu d'une ligne CRI (comme le
        // champ `log` du Docker json-file) est lu en JSON ou en logfmt s'il l'est.
        decoded("logfmt", FormatKind::Logfmt)
        .sample("time=2026-10-19T09:41:02.118+02:00 level=warn msg=\"Cible lente\" target=srv-db-01"),
        decoded("cri", FormatKind::Cri)
        .sample("2026-10-19T07:41:03.502000000Z stdout F level=warn msg=\"Nouvelle tentative\" attempt=2"),
        regex("raw", r#""#, false)
        .sample("Une ligne quelconque"),
    ]
}

/// Profils des sorties d'outils de build. Chaque ligne est un évènement (la dernière
/// alternative de chaque motif reconnaît tout) ; les groupes `nom__N` remplissent la colonne
/// `nom` (voir [`ParserConfig::pattern`]).
pub fn build_profiles() -> Vec<BuiltinProfile> {
    vec![
        // `dotnet build` et MSBuild : `fichier(ligne,colonne): error CS1002: message [projet]`,
        // fichier sans position (`App.csproj : warning NU1902: …` de NuGet), erreurs d'outil
        // (`CSC : error CS5001`), résumé `Build FAILED.` / `Build succeeded.` et
        // décomptes ; journal en terminal de .NET 8 (`failed with 1 error(s)`).
        regex(
            "dotnet-build",
            concat!(
                r"^\s*(?:(?:(?<file>[^\s:(][^(\r\n]*?)\((?<line>\d+)(?:,(?<column>\d+))?(?:,(?<endLine>\d+),(?<endColumn>\d+))?\)",
                r"|(?<file__2>(?:[A-Za-z]:)?[\\/][^\r\n]*?\.\w+|[^\s:(\\/][^\s:(]*[\\/][^\r\n]*?\.\w+|[^\s:(\\/]+\.(?:\w*proj|slnx?|props|targets))",
                r"|(?<tool>[A-Za-z][\w.-]*))\s*:\s*)?(?<level>error|warning|info)\s+(?<code>[A-Za-z]+\d+)\s*:\s*",
                r"(?<message>.*?)(?:\s+\[(?<project>[^\]\r\n]+)\])?\s*$",
                r"|^\s*(?<message__2>Build (?:(?<level__2>(?i:failed))|succeeded)\b.*?)\s*$",
                r"|^\s*(?<message__3>.+? (?<level__3>failed) with [1-9]\d* error\(s\).*?)\s*$",
                r"|^\s*(?<message__4>[1-9]\d* (?<level__4>Error|Warning)\(s\))\s*$",
                r"|^\s*(?<message__5>.*?)\s*$",
            ),
            false,
        )
        .sample("/src/Acme.Shop/Program.cs(12,5): error CS1002: ; expected [/src/Acme.Shop/Acme.Shop.csproj]"),
        // Compilateur TypeScript : `fichier(ligne,colonne): error TS2322: …`, ou
        // `fichier:ligne:colonne - error TS2322: …` (`--pretty`, couleurs retirées), erreurs
        // globales (`error TS5058`), résumé `Found 3 errors` et heures du mode `--watch`.
        regex(
            "tsc",
            concat!(
                r"^(?<file>[^\s(:][^(\r\n]*?)(?:\((?<line>\d+),(?<column>\d+)\)\s*:|:(?<line__2>\d+):(?<column__2>\d+)\s+-)",
                r"\s*(?<level>error|warning|message)\s+(?<code>TS\d+)\s*:\s*(?<message>.*?)\s*$",
                r"|^(?<level__2>error|warning)\s+(?<code__2>TS\d+)\s*:\s*(?<message__2>.*?)\s*$",
                r"|^(?:\[?(?<time>\d{1,2}:\d{2}:\d{2}(?:\s?[AP]M)?)(?:\]\s+|\s+-\s+))?",
                r"(?<message__3>Found [1-9]\d* (?<level__3>error)s?\b.*?)\s*$",
                r"|^\[?(?<time__2>\d{1,2}:\d{2}:\d{2}(?:\s?[AP]M)?)(?:\]\s+|\s+-\s+)(?<message__4>.*?)\s*$",
                r"|^\s*(?<message__5>.*?)\s*$",
            ),
            false,
        )
        .sample("src/app/orders.ts(12,5): error TS2322: Type 'string' is not assignable to type 'number'."),
        // npm (`npm ERR!`, `npm error`, `npm warn`) et Angular CLI : `ng build` (esbuild :
        // `✘ [ERROR] TS2322: …`, emplacement sur la ligne `fichier:ligne:colonne:` suivante),
        // `ng serve` (webpack : `Error: fichier:ligne:colonne - error TS…`), « Failed to
        // compile. », « Application bundle generation failed. ».
        regex(
            "npm",
            concat!(
                r"^npm (?<level>ERR|error|WARN|warn|notice)!?\s+(?<message>.*?)\s*$",
                r"|^\s*(?:[✘▲×X]\s*)?\[(?<level__2>ERROR|WARNING)\]\s+(?:(?<code>(?:TS|NG)\d+):\s*)?",
                r"(?<message__2>.*?)(?:\s+\[plugin (?<plugin>[^\]]+)\])?\s*$",
                r"|^\s*(?<message__3>(?<file>[^\s:(][^(\r\n]*?\.[A-Za-z]\w*):(?<line>\d+):(?<column>\d+):)\s*$",
                r"|^(?:(?<level__3>Error|Warning):\s+)?(?<file__2>[^\s:(][^(\r\n]*?)[(:](?<line__2>\d+)[,:](?<column__2>\d+)\)?",
                r"(?::\s*|\s+-\s+)(?<level__4>error|warning)\s+(?<code__2>(?:TS|NG)\d+)\s*:\s*(?<message__4>.*?)\s*$",
                r"|^\s*(?:[✘×]\s*)?(?<message__5>(?<level__5>Failed) to compile\b.*?|Application bundle generation (?<level__6>failed)\b.*?)\s*$",
                r"|^(?<level__7>Error|Warning):\s+(?<message__6>.*?)\s*$",
                r"|^\s*(?<message__7>.*?)\s*$",
            ),
            false,
        )
        .sample("✘ [ERROR] TS2322: Type 'string' is not assignable to type 'number'. [plugin angular-compiler]"),
        // gcc / g++ (et clang) tels que les lance arduino-cli, make ou CMake :
        // `fichier:ligne:colonne: error|warning|note|fatal error: message [-Wflag]` (`fatal error`
        // est une erreur), chemins Unix
        // ou Windows (`C:\…`), erreurs d'un outil sans fichier (`collect2: error: …`), fin de
        // compilation d'arduino-cli (`Compilation error: …`), erreurs de téléversement
        // (`Error during Upload: …`). Les lignes de contexte (`In function`, `In file included
        // from`, l'extrait de code et son `^~~`), les tailles (`Sketch uses …`) et le nouveau
        // port (`New upload port: …`) restent du texte.
        regex(
            "gcc",
            concat!(
                r"^(?<file>(?:[A-Za-z]:)?[^\s:][^:\r\n]*?):(?<line>\d+):(?:(?<column>\d+):)?\s*",
                r"(?:fatal )?(?<level>error|warning|note):\s*(?<message>.*?)(?:\s+\[(?<code>-W[\w=+.-]+)\])?\s*$",
                r"|^(?<tool>[A-Za-z][\w.+-]*):\s*(?:fatal )?(?<level__2>error|warning|note):\s*(?<message__2>.*?)\s*$",
                r"|^\s*(?<message__3>Compilation (?<level__3>error)\b.*?)\s*$",
                r"|^\s*(?<message__4>(?<level__4>Error) during (?:Upload|Build|Compile)\b.*?)\s*$",
                r"|^\s*(?<level__5>error|warning|Error|Warning):\s+(?<message__5>.*?)\s*$",
                r"|^\s*(?<message__6>.*?)\s*$",
            ),
            false,
        )
        .sample("/home/dev/Arduino/Blink/Blink.ino:7:3: error: 'blinkTwice' was not declared in this scope"),
    ]
}

/// Données du moteur reprises telles quelles par les interfaces (`builtin.json` de
/// `@bestiaire/log-render`) : niveaux communs et noms de chaque niveau, profils intégrés et
/// profils des outils de build.
pub fn builtin_json() -> String {
    let levels: serde_json::Map<String, serde_json::Value> = crate::level::LEVEL_NAMES
        .iter()
        .map(|(level, names)| ((*level).to_owned(), serde_json::json!(names)))
        .collect();
    let data = serde_json::json!({
        "levels": levels,
        "profiles": builtin_profiles(),
        "buildProfiles": build_profiles(),
    });
    let mut json = serde_json::to_string_pretty(&data).unwrap_or_default();
    json.push('\n');
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn builtin_patterns_compile_and_ids_are_unique() {
        let profiles = builtin_profiles();
        let mut ids = std::collections::HashSet::new();
        for profile in &profiles {
            assert!(ids.insert(profile.id.as_str()), "{}", profile.id);
            assert!(!profile.sample.is_empty(), "{}", profile.id);
            if !profile.parser.pattern.is_empty() {
                assert!(regex::Regex::new(&profile.parser.pattern).is_ok(), "{}", profile.id);
            }
        }
        assert_eq!(profiles.last().map(|p| p.id.as_str()), Some(RAW_PROFILE_ID));
    }

    /// Évènements d'un exemple de `fixtures/build/` lu avec un profil de build (couleurs ANSI
    /// retirées) : pour chacun, ses colonnes non vides `nom=valeur` séparées par ` | `.
    fn build_output(profile: &str, file: &str) -> Vec<String> {
        let profile = build_profiles().into_iter().find(|p| p.id == profile).unwrap();
        let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/build").join(file)).unwrap();
        let mut decoder = crate::LineDecoder::new(&profile.parser).unwrap().with_ansi(true);
        let mut entries = decoder.push(&bytes);
        entries.extend(decoder.flush());
        entries
            .iter()
            .map(|entry| {
                decoder
                    .columns()
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !entry.field(*i).is_empty())
                    .map(|(i, c)| format!("{}={}", c.name, entry.field(i)))
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect()
    }

    #[test]
    fn build_samples_match_their_profile() {
        for profile in build_profiles() {
            let regex = regex::Regex::new(&profile.parser.pattern).unwrap();
            let caps = regex.captures(&profile.sample).unwrap();
            let level = caps.name("level").or(caps.name("level__2")).map(|m| m.as_str());
            assert_eq!(
                level,
                Some(if profile.id == "npm" { "ERROR" } else { "error" }),
                "{}",
                profile.id
            );
        }
    }

    #[test]
    fn reads_dotnet_build_output() {
        let lines = build_output("dotnet-build", "dotnet-build.log");
        assert_eq!(lines[0], "message=Determining projects to restore...");
        assert_eq!(
            lines[2],
            "file=/src/Acme.Shop/Services/OrderService.cs | line=42 | column=17 | level=WARN | code=CS8602 \
             | message=Dereference of a possibly null reference. | project=/src/Acme.Shop/Acme.Shop.csproj"
        );
        assert_eq!(
            lines[3],
            "file=/src/Acme.Shop/Program.cs | line=12 | column=5 | level=ERROR | code=CS1002 | message=; expected \
             | project=/src/Acme.Shop/Acme.Shop.csproj"
        );
        assert!(lines[4].starts_with("tool=CSC | level=ERROR | code=CS5001 | message=Program does not contain"));
        assert_eq!(lines[6], "level=ERROR | message=Build FAILED.");
        assert_eq!(lines[10], "level=WARN | message=1 Warning(s)");
        assert_eq!(lines[11], "level=ERROR | message=2 Error(s)");
        assert_eq!(lines[13], "message=Time Elapsed 00:00:02.41");

        // Avertissements de NuGet : un fichier projet sans position, chemin Unix (avec espaces),
        // Windows ou nom seul ; `CSC` reste un outil.
        let nuget = build_output("dotnet-build", "dotnet-nuget.log");
        assert!(
            nuget[0].starts_with("file=/Users/dev/Acme Shop/Acme.Shop/Acme.Shop.csproj | level=WARN | code=NU1902 "),
            "{}",
            nuget[0]
        );
        assert!(
            nuget[1].starts_with("file=C:\\src\\Acme.Shop\\Acme.Shop.csproj | level=WARN | code=NU1903 "),
            "{}",
            nuget[1]
        );
        assert!(nuget[1].ends_with("| project=C:\\src\\Acme.sln"), "{}", nuget[1]);
        assert!(
            nuget[2].starts_with("file=Acme.Tools.csproj | level=WARN | code=NU1603 "),
            "{}",
            nuget[2]
        );
        assert!(
            nuget[3].starts_with("tool=CSC | level=ERROR | code=CS5001 "),
            "{}",
            nuget[3]
        );

        let terminal = build_output("dotnet-build", "dotnet-terminal.log");
        assert_eq!(
            terminal[1],
            "level=ERROR | message=Acme.Shop failed with 1 error(s) and 1 warning(s) (1,2s)"
        );
        assert_eq!(
            terminal[2],
            "file=C:\\src\\Acme Shop\\Program.cs | line=12 | column=5 | level=ERROR | code=CS1002 | message=; expected"
        );
        assert_eq!(
            terminal[5],
            "level=ERROR | message=Build failed with 1 error(s) and 1 warning(s) in 2,1s"
        );
    }

    #[test]
    fn reads_tsc_output_plain_and_pretty() {
        let lines = build_output("tsc", "tsc.log");
        assert_eq!(
            lines[0],
            "file=src/app/orders.ts | line=12 | column=5 | level=ERROR | code=TS2322 \
             | message=Type 'string' is not assignable to type 'number'."
        );
        assert_eq!(
            lines[2],
            "level=ERROR | code=TS5058 | message=The specified path does not exist: 'tsconfig.app.json'."
        );
        assert_eq!(lines[4], "level=ERROR | message=Found 3 errors in 2 files.");
        assert_eq!(lines[8], "message=1  src/app/cart.ts:3");

        let pretty = build_output("tsc", "tsc-pretty.log");
        assert_eq!(
            pretty[0],
            "file=src/app/orders.ts | line=12 | column=5 | level=ERROR | code=TS2322 \
             | message=Type 'string' is not assignable to type 'number'."
        );
        assert_eq!(pretty[2], "message=12     total = '42';");
        assert_eq!(pretty[3], "message=~~~~~");
        assert_eq!(pretty[6], "level=ERROR | message=Found 1 error in src/app/orders.ts:12");
        assert_eq!(
            pretty[8],
            "message=Found 0 errors. Watching for file changes. | time=9:41:02 AM"
        );
    }

    #[test]
    fn reads_npm_and_angular_output() {
        let build = build_output("npm", "angular-build.log");
        assert_eq!(build[0], "message=❯ Building...");
        assert_eq!(
            build[1],
            "level=ERROR | message=Type 'string' is not assignable to type 'number'. | code=TS2322 \
             | plugin=angular-compiler"
        );
        assert_eq!(
            build[3],
            "message=src/app/app.component.ts:12:4: | file=src/app/app.component.ts | line=12 | column=4"
        );
        assert!(build[7].starts_with("level=WARN | message=The left side of this optional chain"));
        assert!(build[7].ends_with("operator. | code=NG8107 | plugin=angular-compiler"));
        assert_eq!(
            build[9],
            "message=src/app/app.component.html:3:22: | file=src/app/app.component.html | line=3 | column=22"
        );
        assert_eq!(
            build[13],
            "level=ERROR | message=Application bundle generation failed. [2.415 seconds]"
        );

        let serve = build_output("npm", "angular-serve.log");
        assert_eq!(
            serve[2],
            "level=ERROR | message=Type 'string' is not assignable to type 'number'. | code=TS2322 \
             | file=src/app/app.component.ts | line=12 | column=5"
        );
        assert!(serve[7].starts_with("level=WARN | message=/src/acme-shop/src/app/orders/orders.component.ts depends"));
        assert_eq!(serve[9], "level=ERROR | message=Failed to compile.");
        assert_eq!(serve[10], "message=✔ Compiled successfully.");

        let npm = build_output("npm", "npm.log");
        assert_eq!(npm[1], "message=> acme-shop@1.0.0 build");
        assert_eq!(
            npm[4],
            "level=WARN | message=deprecated inflight@1.0.6: This module is not supported, and leaks memory."
        );
        assert_eq!(
            npm[5],
            "level=INFO | message=New minor version of npm available! 10.8.2 -> 10.9.0"
        );
        assert_eq!(npm[6], "level=ERROR | message=code 1");
        assert_eq!(npm[9], "level=ERROR | message=code ELIFECYCLE");
    }

    #[test]
    fn reads_gcc_output_of_arduino_cli() {
        let compile = build_output("gcc", "arduino-compile.log");
        assert_eq!(compile[1], "message=Detecting libraries used...");
        assert_eq!(
            compile[3],
            "message=/home/dev/Arduino/Blink/Blink.ino: In function 'void loop()':"
        );
        assert_eq!(
            compile[4],
            "file=/home/dev/Arduino/Blink/Blink.ino | line=7 | column=3 | level=ERROR \
             | message='blinkTwice' was not declared in this scope"
        );
        assert_eq!(compile[5], "message=7 |   blinkTwice();");
        assert_eq!(
            compile[7],
            "file=/home/dev/Arduino/Blink/Blink.ino | line=5 | column=7 | level=WARN \
             | message=unused variable 'count' | code=-Wunused-variable"
        );
        assert_eq!(
            compile[10],
            "message=In file included from /home/dev/Arduino/Blink/Blink.ino:2:"
        );
        assert_eq!(
            compile[11],
            "file=/home/dev/Arduino/libraries/Blinker/src/Blinker.h | line=10 | column=3 | level=INFO \
             | message=declared here"
        );
        assert_eq!(
            compile[14],
            "file=C:\\Users\\dev\\Documents\\Arduino\\Blink\\src\\Sensors.cpp | line=3 | column=10 | level=ERROR \
             | message=Wire2.h: No such file or directory"
        );
        assert_eq!(
            compile[18],
            "message=/tmp/arduino/sketches/ABC/sketch/Blink.ino.cpp.o: in function 'loop':"
        );
        assert_eq!(
            compile[20],
            "level=ERROR | message=ld returned 1 exit status | tool=collect2"
        );
        assert_eq!(compile[21], "message=exit status 1");
        assert_eq!(
            compile[23],
            "level=ERROR | message=Compilation error: 'blinkTwice' was not declared in this scope"
        );

        let upload = build_output("gcc", "arduino-upload.log");
        assert!(upload[0].starts_with("message=Sketch uses 924 bytes"), "{}", upload[0]);
        assert_eq!(upload[4], "message=New upload port: /dev/ttyACM1 (serial)");
        assert_eq!(
            upload[7],
            "message=Writing | ################################################## | 100% 0.15s"
        );
        assert_eq!(
            upload[10],
            "level=ERROR | message=Error during Upload: uploading error: uploading error: exit status 1"
        );
    }

    /// Évènements d'un exemple de `fixtures/` lu avec un profil intégré : (colonnes non vides
    /// `nom=valeur` séparées par ` | `, nombre de lignes).
    fn log_events(profile: &str, file: &str) -> Vec<(String, u32)> {
        let profile = builtin_profiles().into_iter().find(|p| p.id == profile).unwrap();
        let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(file)).unwrap();
        let mut decoder = crate::LineDecoder::new(&profile.parser).unwrap();
        let mut entries = decoder.push(&bytes);
        entries.extend(decoder.flush());
        entries
            .iter()
            .map(|entry| {
                let fields: Vec<String> = decoder
                    .columns()
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !entry.field(*i).is_empty())
                    .map(|(i, c)| format!("{}={}", c.name, entry.field(i)))
                    .collect();
                (fields.join(" | "), entry.line_count)
            })
            .collect()
    }

    #[test]
    fn reads_serilog_and_dotnet_systemd_consoles() {
        let serilog = log_events("serilog-console", "serilog-console.log");
        assert_eq!(serilog.len(), 6);
        assert_eq!(
            serilog[2].0,
            "timestamp=09:41:02 | level=INFO | logger=Acme.Commandes.CommandesController | message=Lecture de la commande 42"
        );
        // Un message qui commence par un mot suivi de « : » n'est pas pris pour un logger.
        assert_eq!(
            serilog[3].0,
            "timestamp=09:41:02 | level=WARN | message=Requête lente : 2840 ms"
        );
        // Exception rattachée à son évènement.
        assert_eq!(serilog[4].1, 4);

        let systemd = log_events("aspnetcore-systemd", "aspnetcore-systemd.log");
        assert_eq!(systemd.len(), 6);
        assert_eq!(
            systemd[3].0,
            "level=WARN | logger=Microsoft.AspNetCore.HttpsPolicy.HttpsRedirectionMiddleware | eventId=3 \
             | message=Failed to determine the https port for redirect."
        );
        assert_eq!(crate::level::normalize("<3>"), Some("ERROR"));
    }

    /// La copie lue par les interfaces est à jour. `BESTIAIRE_BLESS=1 cargo test -p
    /// bestiaire-logparse` la régénère.
    #[test]
    fn interface_copy_is_up_to_date() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/log-render/src/builtin.json");
        let expected = builtin_json();
        if std::env::var_os("BESTIAIRE_BLESS").is_some() {
            std::fs::write(&path, &expected).unwrap();
        }
        let actual = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            actual == expected,
            "packages/log-render/src/builtin.json n'est pas à jour : BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse"
        );
    }
}
