use std::collections::{HashMap, hash_map};

pub fn hash_map_printing() {
    //
    let mut users: HashMap<String, u32> = HashMap::new();
    users.insert("MUKUL".to_lowercase(), 25);
    users.insert("Alice".to_lowercase(), 30);

    let age = users.get("mukul");
    println!("age: {:?}", age);

    users.insert("Mukul".to_string(), 26);
    users.insert("mukul".to_lowercase(), 28);

    println!("users: {:?}", users);

    match users.get("mukuldk") {
        Some(a) => println!("age: {}", a),
        None => println!("Not found."),
    }

    users.remove("Mukul");

    println!("users: {:?}", users);

    if users.contains_key("lal") {
        println!("lal is presetn");
    } else {
        println!("lal is not present.");
    }
    // R: ---------------------------------------------------------------------------------------------------------------------

    let words = ["rust", "linux", "rust", "linux", "rust"];
    let mut counts = HashMap::new();

    for word in words {
        *counts.entry(word).or_insert(0) += 1;
    }

    println!("counts:{:?}", counts);

    let mut lang: HashMap<String, u32> = hash_map::HashMap::new();

    lang.insert("Rust".to_string(), 2015);
    lang.insert("Python".to_string(), 1991);
    lang.insert("C".to_string(), 1972);

    let rust_year = lang.get("Rust");

    println!("lang: {:?}", lang);

    let language = String::from("go");
    lang.insert(language, 2010);

    // println!("{}", language);

    let mut scores: HashMap<String, u32> = hash_map::HashMap::new();

    // G: if not exists then only insert if exists fetch data.
    scores.entry("alice".to_string()).or_insert(10);
    let x1 = scores.entry("alice".to_string());
    println!("x1: {:?}", x1,); // => 10
    let x2 = scores.entry("alice".to_string()).or_insert(20);
    println!("x2: {:?}", x2,); // => 10
    scores.entry("bob".to_string()).or_insert(30);

    println!("Scores: {:?}", scores);
    scores.entry("alice".to_string());

    *scores.entry("alice".to_string()).or_insert(0) += 5; // incriment
    // * to de-refer | entry() => find alice
    // or_insert(0) => insert 0 if not exists OR if exists fetch orignal value. + increment.
}
