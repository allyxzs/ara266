use ara266::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("demo") {
        "demo" => print!("{}", demo()),
        "planejar" => {
            let txt = std::fs::read_to_string(args.get(1).expect("uso: ara266 planejar arquivo.json")).unwrap();
            match json::parse(&txt).and_then(|d| planejar(&d)) {
                Ok(r) => println!("{}", r.render()),
                Err(e) => { eprintln!("erro: {}", mascarar(&e)); std::process::exit(1); }
            }
        }
        "grafico" => {
            let svg = grafico_svg();
            if let Some(dest) = args.get(1) { std::fs::write(dest, svg).unwrap(); } else { print!("{}", svg); }
        }
        "serve" => serve(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(PORTA)),
        "--version" | "-V" => println!("ara266 {}", VERSAO),
        _ => { eprintln!("uso: ara266 [demo|planejar arquivo.json|grafico [saida.svg]|serve [porta]|--version]"); std::process::exit(2); }
    }
}
