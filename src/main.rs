use anyhow::Result;
use clap::Parser;
use cli_clipboard;
use rand::{thread_rng, Rng};

static WORDS_FILE: &'static str = include_str!("words.txt");

#[derive(Parser, Debug)]
#[clap(version)]
struct Args {
    #[clap(short, long, default_value_t = 5)]
    num: u32,
    #[clap(short, long, default_value_t = false)]
    quiet: bool,
    #[clap(short, long, default_value_t = false)]
    spaces: bool,
    #[clap(short, long, default_value_t = String::new() )]
    token: String,
}

fn init() -> Result<Args> {
    let args = Args::parse();
    Ok(args)
}

fn main() -> Result<()> {
    let args: Args = init()?;

    let file = WORDS_FILE.to_string();
    let lines: Vec<&str> = file.split("\n").collect::<Vec<&str>>();

    let len = lines.len();

    // determine the seperator
    let mut token = if args.spaces {
        " ".to_string()
    } else {
        args.token
    };

    let mut words: String = "".to_string();

    for i in 0..args.num {
        let mut gen = thread_rng();
        let n = gen.gen_range(1..len);
        let word = lines[n];

        // handle last word
        token = if (i + 1) == args.num {
            "".to_string()
        } else {
            token
        };

        // update
        words = format!("{}{}{}", words, word, token);
    }

    if !args.quiet {
        println!("{}", words);
    }

    let _ = cli_clipboard::set_contents(words.as_str().to_owned());

    Ok(())
}
