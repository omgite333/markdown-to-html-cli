use clap::Parser;
use maud::{DOCTYPE , Markup ,html};
use pulldown_cmark::{Options,Parser as MarkdownParser , html};
use std::{fs, path::PathBuf};

#[derive(Parser,Debug)]
struct Args{

    ///Input markdown file path
    #[arg(short,long)]
    input:String,

     ///Input html file path
      #[arg(short,long)]
    output:Option<PathBuf>,
}

fn render_html_page(content:&str) ->Markup {
html!{

    (DOCTYPE)
html {
head{

head{

    meta charset="UTF-8";
    title{"markdown to html output"}
}
body{
    (maud::PreEscaped(content.to_string()))
    }
}
}

}
}

fn main() {
  let args = Args::parse();
  let markdown_input = fs::read_to_string(&args.input).expect("fail to read the code");

  let mut options = Options::empty();
  options.insert(Options::ENABLE_STRIKETHROUGH);

  let parser = MarkdownParser::new_ext(&markdown_input, options);

  let mut html_output = String::new();
  html::push_html(&mut html_output, parser);

  let full_html_output = render_html_page(&html_output).into_string();

match &args.output {
    Some(path) =>fs::write(path, full_html_output).expect("failed to write html code"),
    None=>println!("path not provided"),
}
}
