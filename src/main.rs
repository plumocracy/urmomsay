use std::env;

fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::from("..."));
    }

    lines
}

fn speech_bubble(lines: &[String]) -> String {
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);

    let mut out = String::new();

    out.push(' ');
    out.push_str(&"_".repeat(width + 2));
    out.push('\n');

    if lines.len() == 1 {
        out.push_str(&format!("< {:width$} >\n", lines[0], width = width));
    } else {
        for (i, line) in lines.iter().enumerate() {
            let left = if i == 0 {
                "/"
            } else if i == lines.len() - 1 {
                "\\"
            } else {
                "|"
            };

            let right = if i == 0 {
                "\\"
            } else if i == lines.len() - 1 {
                "/"
            } else {
                "|"
            };

            out.push_str(&format!(
                "{} {:width$} {}\n",
                left,
                line,
                right,
                width = width
            ));
        }
    }

    out.push(' ');
    out.push_str(&"-".repeat(width + 2));
    out.push('\n');

    out
}

fn mom_art() -> &'static str {
    r#"
      ( @ @ )  ( @ @ )          
    (@  ~~~~~~  @) @@            
   (@  /'''''''\ @)              
   (@  | ^   ^ | @)              
    (@  |  >  |  @)             
    (@  | \___/ |  @)             
     (@ \______/ @)               
         |    |                   
   ~~~~~~|    |~~~~~~             
  /  /   |    |   \  \           
 | /  ~~~|    |~~~  \ |           
 |/   (  )    (  )   \|           
 |   /  ________  \   |          
 |  | / |  BOW  | \ |  |         
 |  |   | (  ><) |   |  |        
  \  \  |________|  /  /          
   \  ~~~~~~~~~~~~~~  /           
   /~~~~~~~~~~~~~~~~~~~~\          
  / /  ~~~~~~~~~~~~~~  \ \        
 / /  /                \ \ \      
/ /  /  *  *  *  *  *   \ \ \    
\/  /___________________  \/      
     |   |         |   |          
     |   |         |   |          
    _|___|_       _|___|_         
   /______/       \______\        
"#
}

fn main() {
    let message = env::args().skip(1).collect::<Vec<String>>().join(" ");

    if message.trim().is_empty() {
        eprintln!("usage: urmomsay <message>");
        std::process::exit(1);
    }

    let lines = wrap_text(&message, 40);

    print!("{}", speech_bubble(&lines));
    println!("{}", mom_art());
}
