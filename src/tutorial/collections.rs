use std::collections::HashMap; // We need to explicitly `use` HashMap from the standard library

pub fn run_collections_examples() {
    println!("\n--- Collections Examples ---");

    // -------------------------------------------------------------------------
    // 1. Vectors (`Vec<T>`) - Resizable Lists
    // -------------------------------------------------------------------------
    println!("\n### 1. Vectors (`Vec<T>`) ###");

    // Creating an empty vector
    let mut v: Vec<i32> = Vec::new(); // Explicit type annotation required for empty Vec
    // Type annotation optional if elements are immediately pushed
    // let mut v = Vec::new(); // Rust infers if you push
    v.push(5);
    v.push(6);
    v.push(7);
    println!("Vector v after pushes: {:?}", v);

    // Creating a vector with initial values using the `vec!` macro
    let mut v2 = vec![1, 2, 3]; // `vec!` macro infers type (i32 in this case)
    println!("Vector v2 initially: {:?}", v2);

    // Accessing elements
    // a) Using indexing (returns a reference `&T`, panics on out-of-bounds)
    let third_element = &v2[2];
    println!("Third element of v2: {}", third_element);
    // let nonexistent = &v2[10]; // This would cause a runtime panic!

    // b) Using `get` method (returns `Option<&T>`, safe for out-of-bounds)
    match v2.get(2) { // `get` returns `Some(value)` if exists, `None` if out of bounds
        Some(third) => println!("Third element safely: {}", third),
        None => println!("There is no third element."),
    }

    match v2.get(10) {
        Some(nonexistent) => println!("Nonexistent element: {}", nonexistent),
        None => println!("There is no 11th element (index 10)."),
    }

    // Iterating over vectors
    println!("Iterating over v2 (immutable references):");
    for i in &v2 { // `&v2` creates an immutable borrow of the vector
        println!("{}", i);
    }

    println!("Iterating over v2 (mutable references) and modifying:");
    for i in &mut v2 { // `&mut v2` creates a mutable borrow
        *i += 50; // Dereference `i` to modify the value it points to
    }
    println!("Vector v2 after modification: {:?}", v2);

    // Iterating and taking ownership (v2 will be consumed after this loop)
    // println!("Iterating over v2 (taking ownership):");
    // for i in v2 { // `v2` itself is moved here
    //     println!("{}", i);
    // }
    // println!("v2 after ownership move: {:?}", v2); // COMPILE-TIME ERROR! v2 moved

    // Storing different enum variants in a Vector (demonstrates enum power)
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    println!("Spreadsheet row: {:?}", row);

    // Accessing and matching an enum variant from a vector
    if let Some(cell) = row.get(1) {
        match cell {
            SpreadsheetCell::Text(s) => println!("Text cell content: {}", s),
            _ => println!("This is not a text cell."),
        }
    }


    // -------------------------------------------------------------------------
    // 2. Hash Maps (`HashMap<K, V>`) - Key-Value Pairs
    // -------------------------------------------------------------------------
    println!("\n### 2. Hash Maps (`HashMap<K, V>`) ###");

    // Creating a new, empty HashMap
    let mut scores = HashMap::new(); // Type infered when elements are inserted

    // Inserting key-value pairs
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("Scores HashMap: {:?}", scores);

    // Accessing a value by key (`get` returns `Option<&V>`)
    let team_name = String::from("Blue");
    let score = scores.get(&team_name); // `&team_name` for lookup (borrow)
    match score {
        Some(s) => println!("Score for Blue team: {}", s),
        None => println!("Blue team has no score."),
    }

    // Overwriting a value (if key exists)
    scores.insert(String::from("Blue"), 25);
    println!("Scores after Blue team's score changed: {:?}", scores);

    // Using `entry()` to insert only if key is not present
    // Useful for default values or "upsert" operations
    scores.entry(String::from("Yellow")).or_insert(50); // Will NOT change, Yellow already exists
    scores.entry(String::from("Green")).or_insert(30); // WILL insert, Green does not exist
    println!("Scores after entry() usage: {:?}", scores);

    // Iterating over HashMap (order is not guaranteed)
    println!("Iterating over scores:");
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // Word count example (common HashMap use case)
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word.to_string()).or_insert(0); // `to_string()` converts `&str` to `String`
        *count += 1; // Dereference `count` to modify the value in the map
    }
    println!("Word counts: {:?}", map);
}
