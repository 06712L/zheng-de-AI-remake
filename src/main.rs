use dialoguer::{Select, theme::ColorfulTheme, console::Term};


// Main menu
fn main() -> Result<(), dialoguer::Error> {
    loop {
        let term: Term = Term::stderr();
        term.clear_screen()?;
        let option = ["開始對話", "退出"];
        println!("正德AI Rmake");
        let choise = Select::with_theme(&ColorfulTheme::default())
            .default(0)
            .items(&option)
            .clear(true)
            .interact()?;

        match choise {
            0 => todo!("裡面富含Roll wood! 退!"),
            1 => {
                println!("Oh, bye!");
                break;
            },
            _ => panic!("你幹了啥？"),
        }
    }
    Ok(())
}
