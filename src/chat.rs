use dialoguer::{Input, console::Term, theme::ColorfulTheme};
use std::{
    io::{Write, stderr},
    thread::sleep,
    time::Duration,
};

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
    let ai_name = String::from("正德AI");
    aiprint!(ai_name, String::from("你好, 我是正德AI"));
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
            if input.contains("滾木") || input.to_ascii_lowercase().contains("roll wood") {
                match n {
                    0..25 => output.push_str("什麼？"),
                    25..50 => output.push_str("我不是禁止空輸入嗎？"),
                    50..75 => output.push_str("我到底陷入了怎樣的麻煩？"),
                    75..100 => output.push_str("為何啥都沒有"),
                    _ => {}
                }
            } else if input.contains("我應該使用什麼操作系統")
                || input
                    .to_ascii_lowercase()
                    .contains("which operating system should i use")
                || input.to_ascii_lowercase().contains("which os should i use")
            {
                sleep(Duration::from_secs(2));
                match n {
                    0..5 => output.push_str("建議使用Windows系統"),
                    5 => output.push_str("建議使用窗戶們系統"),
                    6..10 => output.push_str("建議使用Roll Wood OS"),
                    10..40 => output.push_str("使用MacOS"),
                    40..50 => output.push_str("I use Arch Linux btw."),
                    50..95 => output.push_str("強烈建議使用Fedora Linux"),
                    95..100 => output.push_str("使用神秘Manjaro"),
                    _ => {}
                }
            } else if input.to_ascii_lowercase().contains("i use arch") {
                sleep(Duration::from_secs(1));
                match n {
                    0..45 => {
                        aiprint!(
                            ai_name,
                            "NO NO NO NO NO NO NO NO NO NO NO NO NO NO NO!!!!!!!!!!!!!!!!!!!!"
                        );
                        aiprint!(ai_name, "GET OUT!!!");
                        sleep(Duration::from_secs(2));
                        return Ok(());
                    }
                    45..100 => output.push_str("不! 你應該用Fedora Linux!"),
                    _ => {}
                }
            } else if input.to_ascii_lowercase().contains("你是誰") {
                match n {
                    0..65 => output.push_str("我是正德AI, 由06712L開發"),
                    65..100 => output.push_str("快用Linux不然窗戶會破裂"),
                    _ => {}
                }
            } else if input.contains("注意事項") {
                match n {
                    0..20 => output.push_str("1. 不要直視校長的頭\n2. 不要吃原味芝士雪豹\n3. 接受Linux\n4. 不要吃掉別人的熱狗"),
                    20..100 => {
                        sleep(Duration::from_secs(1));
                        output.push_str("Roll wood");
                    },
                    _ => {}
                }
            } else {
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
