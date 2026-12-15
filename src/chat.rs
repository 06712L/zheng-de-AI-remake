use std::{io::{Write, stderr}, str::FromStr, thread::sleep, time::Duration};
use dialoguer::{Input, console::Term, theme::ColorfulTheme};

macro_rules! aiprint {
    ($name: expr, $output: expr) => {
        eprint!("{}: ", $name);
        for c in $output.chars() {
            eprint!("{c}");
            sleep(Duration::from_millis(100));
            stderr().flush().unwrap();
        }
        eprintln!("");
    };
}

pub fn chat() -> Result<(), dialoguer::Error> {
    let term = Term::stderr();
    term.clear_screen()?;
    let mut quiet_mode = false;
    let ai_name = String::from_str("正德AI").unwrap();
    aiprint!(ai_name, String::from_str("你好, 我是正德AI").unwrap());
    loop {
        eprint!("You: ");
        stderr().flush().unwrap();
        let input: String = Input::with_theme(&ColorfulTheme::default())
            .allow_empty(true)
            .interact_text()?;
        
        if input.eq("quit") || input.eq("退出") || input.eq("離開") {
            println!("退出對話中...");
            sleep(Duration::from_secs(3));
            return Ok(());
        }
        if !input.is_empty() && !quiet_mode {
            let mut output = String::new();
            let n = rand::random_range(0..100);
            if input.eq("滾木") || input.to_ascii_lowercase().eq("roll wood") {
                match n {
                    0..25 => output.push_str("什麼？"),
                    25..50 => output.push_str("我不是禁止空輸入嗎？"),
                    50..75 => output.push_str("我到底陷入了怎樣的麻煩？"),
                    75..100 => output.push_str("為何啥都沒有"),
                    _ => {}
                }
            }
            else {
                match n {
                    0..50 => output.push_str("你在說啥呢？"),
                    50..100 => output.push_str("我不道啊"),
                    _ => {}
                }
            }
            aiprint!(ai_name, output);
            if rand::random_range(0..100) == 99 {
                quiet_mode = true;
            } 
        }
    }
}
