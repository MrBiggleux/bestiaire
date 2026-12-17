//! Terminaux réels : un interpréteur du système lancé dans un pseudo-terminal.

#![cfg(unix)]

use std::sync::mpsc;
use std::time::{Duration, Instant};

use bestiaire_terminal::{Command, Event, ExitStatus, Prompt, Size, Terminal, Terminals};

/// Sortie lue jusqu'à la fin du programme (ou le délai).
struct Run {
    rx: mpsc::Receiver<Event>,
    output: Vec<u8>,
    answered: bool,
}

impl Run {
    fn sink() -> (impl FnMut(Event) + Send + 'static, Self) {
        let (tx, rx) = mpsc::channel();
        (
            move |e| {
                let _ = tx.send(e);
            },
            Self {
                rx,
                output: Vec::new(),
                answered: false,
            },
        )
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.output).into_owned()
    }

    /// Lit jusqu'à voir `needle` dans la sortie.
    fn until(&mut self, needle: &str) {
        let end = Instant::now() + Duration::from_secs(10);
        while !self.text().contains(needle) {
            let left = end.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(Event::Output(b)) => self.output.extend(b),
                Ok(Event::Answered) => self.answered = true,
                Ok(Event::Exit(_)) | Err(_) => panic!("« {needle} » absent de : {}", self.text()),
            }
        }
    }

    fn exit(&mut self) -> ExitStatus {
        loop {
            match self.rx.recv_timeout(Duration::from_secs(10)) {
                Ok(Event::Output(b)) => self.output.extend(b),
                Ok(Event::Answered) => self.answered = true,
                Ok(Event::Exit(status)) => return status,
                Err(_) => panic!("pas de fin : {}", self.text()),
            }
        }
    }
}

fn sh(script: &str) -> Command {
    Command::new("/bin/sh").arg("-c").arg(script)
}

#[test]
fn sortie_puis_fin() {
    let (sink, mut run) = Run::sink();
    let _t = Terminal::spawn(sh("printf 'bonjour é\\n'; exit 3"), Size::default(), sink).unwrap();
    let status = run.exit();
    assert_eq!(status.code, Some(3));
    assert!(run.text().contains("bonjour é"), "{}", run.text());
}

#[test]
fn saisie_dans_un_interpreteur() {
    let (sink, mut run) = Run::sink();
    let t = Terminal::spawn(Command::new("/bin/sh"), Size::default(), sink).unwrap();
    t.write(b"echo $((40+2))\r").unwrap();
    run.until("42");
    t.write(b"exit\r").unwrap();
    assert_eq!(run.exit().code, Some(0));
}

#[test]
fn taille_et_redimensionnement() {
    let (sink, mut run) = Run::sink();
    let t = Terminal::spawn(Command::new("/bin/sh"), Size::new(30, 100), sink).unwrap();
    t.write(b"stty size; echo fin-1\r").unwrap();
    run.until("30 100");
    t.resize(Size::new(12, 61)).unwrap();
    t.write(b"stty size; echo fin-2\r").unwrap();
    run.until("12 61");
    t.kill();
    run.exit();
}

#[test]
fn environnement_du_programme_seulement() {
    let (sink, mut run) = Run::sink();
    let cmd = sh("echo \"[$BESTIAIRE_ESSAI] [$TERM] [${HOME:-vide}]\"")
        .env("BESTIAIRE_ESSAI", "valeur")
        .env_remove("HOME");
    let _t = Terminal::spawn(cmd, Size::default(), sink).unwrap();
    run.exit();
    assert!(
        run.text().contains("[valeur] [xterm-256color] [vide]"),
        "{}",
        run.text()
    );
    assert!(std::env::var_os("BESTIAIRE_ESSAI").is_none());
}

#[test]
fn reponse_a_l_invite_sans_echo() {
    let (sink, mut run) = Run::sink();
    let script = "printf 'Enter password: '; stty -echo; read p; stty echo; echo; echo \"lu:${#p}\"";
    let cmd = sh(script).answer(Prompt::new("password:", "s3cret"));
    let _t = Terminal::spawn(cmd, Size::default(), sink).unwrap();
    run.exit();
    assert!(run.answered);
    assert!(run.text().contains("lu:6"), "{}", run.text());
    assert!(!run.text().contains("s3cret"), "le secret ne s'affiche pas");
}

#[test]
fn pas_de_secret_si_l_echo_reste_actif() {
    let (sink, mut run) = Run::sink();
    let cmd = sh("printf 'Password: '; read p; echo \"lu:${#p}\"").answer(Prompt::new("password:", "s3cret"));
    let t = Terminal::spawn(cmd, Size::default(), sink).unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    t.write(b"\r").unwrap();
    run.exit();
    assert!(!run.answered);
    assert!(!run.text().contains("s3cret"), "{}", run.text());
    assert!(run.text().contains("lu:0"), "{}", run.text());
}

#[test]
fn programme_introuvable() {
    let err = Terminal::spawn(Command::new("/nulle/part/absent"), Size::default(), |_| {}).unwrap_err();
    assert_eq!(err.code, bestiaire_terminal::ErrorCode::Spawn);
    assert_eq!(err.subject.as_deref(), Some("/nulle/part/absent"));
}

#[test]
fn arriere_plan_ne_bloque_pas_la_fin() {
    let (sink, mut run) = Run::sink();
    let started = Instant::now();
    let _t = Terminal::spawn(sh("sleep 30 & echo parti"), Size::default(), sink).unwrap();
    assert_eq!(run.exit().code, Some(0));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn registre() {
    let terminals = Terminals::new();
    let (sink, mut run) = Run::sink();
    let id = terminals.open(Command::new("/bin/sh"), Size::default(), sink).unwrap();
    assert_eq!(terminals.len(), 1);
    terminals.write(id, b"echo ok-registre\r").unwrap();
    run.until("ok-registre");
    terminals.write(id, b"exit\r").unwrap();
    run.exit();
    // Retiré de lui-même à la fin du programme.
    let end = Instant::now() + Duration::from_secs(2);
    while !terminals.is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(terminals.is_empty());
    assert!(terminals.write(id, b"x").is_err());

    let (sink, mut run) = Run::sink();
    let id = terminals.open(Command::new("/bin/sh"), Size::default(), sink).unwrap();
    terminals.close(id);
    run.exit();
    assert!(terminals.write(id, b"x").is_err());
}
