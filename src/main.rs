use std::{collections::HashMap, env, fs, io};

#[derive(Clone)]
struct MetaData {
    url: String,
    visits: u32,
}

fn load() -> HashMap<String, MetaData> {
    let Ok(contents) = fs::read_to_string("data.txt")  else {
        return HashMap::new();
    };

    contents
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');

            let id = fields.next()?;
            let url = fields.next()?;
            let visits = fields.next()?.parse().ok()?;

            Some((
                id.to_string(),
                MetaData {
                    url: url.to_string(),
                    visits,
                },
            ))
        })
        .collect()
}

fn save(hm: &HashMap<String, MetaData>) -> io::Result<()> {
    let mut new_contents = String::new();

    for (id, data) in hm {
        new_contents.push_str(&format!("{}\t{}\t{}\n", id, data.url, data.visits));
    }

    fs::write("data.txt", new_contents)
}

fn to_base62(mut n: u64) -> String {
    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    if n == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(ALPHABET[(n % 62) as usize]);
        n /= 62;
    }
    buf.reverse();
    String::from_utf8(buf).unwrap() // safe: alphabet is ASCII
}

fn shorten(url: &str, hm: &mut HashMap<String, MetaData>) -> String {
    if let Some((id, _)) = hm.iter().find(|(_, data)| data.url == url) {
        return id.clone();
    };

    let id = to_base62(hm.len() as u64);
    let data = MetaData {
        url: url.to_string(),
        visits: 0,
    };

    hm.insert(id.clone(), data);
    id
}

fn resolve(id: &str, hm: &mut HashMap<String, MetaData>) -> Option<MetaData> {
    hm.get_mut(id).map(|data| {
        data.visits += 1;
        data.clone()
    })
}

fn main() {
    let mut hm = load();

    let args: Vec<String> = env::args().skip(1).collect();
    let arg = args.get(1).map(|a| a.as_str());

    if args.is_empty() {
        println!(
            "Usage:
shorten -- Insert an URL in the shortened table
resolve -- Get the details of an URL present in the shortend table
            "
        );

        return;
    }

    match (args[0].as_str(), arg) {
        ("shorten", Some(url)) => {
            let id = shorten(url, &mut hm);
            println!("Shortened id: {id}");
        }
        ("resolve", Some(id)) => match resolve(id, &mut hm) {
            Some(data) => println!("URL: {}\nVisits: {}", data.url, data.visits),
            None => println!("Shorted id doesnt correspond to any url in the table"),
        },
        ("shorten" | "resolve", None) => eprintln!("Missing argument"),
        _ => println!("Unknown command"),
    }

    if let Err(_) = save(&hm) {
        eprintln!("Error while saving")
    };
}
