//! Serveur MCP stdio au-dessus des cas d'usage Localize Studio.
//!
//! Lecture et validation d'abord ; l'écriture exige un aperçu, un hash de
//! précondition et une confirmation explicite. Aucun appel réseau, aucun shell.

use std::io::{self, BufRead, Write};

mod protocol;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = protocol::dispatch_line(&line) {
            if writeln!(stdout, "{response}").is_err() {
                break;
            }
            let _ = stdout.flush();
        }
    }
}
