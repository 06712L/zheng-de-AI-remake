#![allow(non_upper_case_globals)]

mod chat;
use dialoguer::{Select, theme::ColorfulTheme, console::Term};


// Main menu
fn main() -> Result<(), dialoguer::Error> {
    loop {
        let term: Term = Term::stderr();
        term.clear_screen()?;
        let option = ["開始對話", "退出"];
        eprintln!("正德AI Rmake");
        let choice = Select::with_theme(&ColorfulTheme::default())
            .default(0)
            .items(&option)
            .report(false)
            .clear(true)
            .interact()?;

        match choice {
            0 => chat::chat()?,
            1 => {
                println!("Oh, bye!");
                break;
            },
            _ => panic!("你幹了啥？"),
        }
    }
    Ok(())
}
