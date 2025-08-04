// Derive traits for printing and comparison for debugging and convenience
// `Debug` allows printing with `{:?}` or `{:#?}` for pretty print
// `PartialEq` and `Eq` allow equality comparison
#[derive(Debug, PartialEq, Eq)]
// 1. Classic Struct (with named fields)
// `pub` makes the struct and its fields publicly accessible.
pub struct User {
    pub active: bool,
    pub username: String, // String is a growable, heap-allocated string
    pub email: String,
    pub sign_in_count: u64,
}

// Implementations block for the `User` struct
// Methods and associated functions are defined here
impl User {
    // Associated function (like a static method in C#/Java, or a plain function that returns a struct in C)
    // Often used as a "constructor"
    pub fn new(email: String, username: String) -> User {
        User {
            active: true,
            username, // Shorthand: if field name and variable name are the same
            email,
            sign_in_count: 1,
        }
    }

    // Method (takes `self` as its first parameter)
    // `&self` means it takes an immutable reference to the instance (read-only access)
    pub fn get_domain(&self) -> &str {
        self.email.split('@').nth(1).unwrap_or("unknown")
    }

    // Method that takes a mutable reference to `self`
    // Allows modification of the instance's data
    pub fn increment_sign_in_count(&mut self) {
        self.sign_in_count += 1;
    }

    // Method that takes ownership of `self`
    // Consumes the instance and often returns a new one or frees resources
    pub fn deactivate(mut self) -> User { // `mut self` if you need to modify it before moving
        self.active = false;
        self // Return the modified (now owned) instance
    }
}



#[derive(Debug)]
// 2. Tuple Structs
pub struct Color(pub i32, pub i32, pub i32); // RGB

#[derive(Debug)] 
pub struct Point(pub i32, pub i32, pub i32); // XYZ


#[derive(Debug)]
// 3. Unit-Like Structs
// No fields, useful when you need to implement a trait on some type but don't need data.
pub struct AlwaysTrue; // Represents a concept, not data


#[derive(Debug, PartialEq)]
// Enums allow you to define a type by enumerating its possible variants.
// Similar to C enums, but vastly more powerful, especially with associated data.
pub enum Message {
    Quit,                       // A variant with no data
    Move { x: i32, y: i32 },    // A variant with named fields (anonymous struct)
    Write(String),              // A variant with a single String value (tuple struct)
    ChangeColor(i32, i32, i32), // A variant with three i32 values (tuple struct)
}

impl Message {
    pub fn process(&self) {
        // `match` expression is commonly used with enums
        match self {
            Message::Quit => {
                println!("The Quit message has no data.");
            }
            Message::Move { x, y } => {
                println!("Move to x: {}, y: {}", x, y);
            }
            Message::Write(text) => { // `text` is automatically extracted from the String
                println!("Text message: {}", text);
            }
            Message::ChangeColor(r, g, b) => { // `r`, `g`, `b` are extracted
                println!("Change color to R: {}, G: {}, B: {}", r, g, b);
            }
        }
    }

    pub fn is_quit(&self) -> bool {
        // `if let` is a concise way to handle a single match arm
        if let Message::Quit = self {
            true
        } else {
            false
        }
    }
}

// The main function for this module
pub fn run_custom_types_examples() {
    println!("\n--- Structs Examples ---");

    // Creating an instance of a classic struct
    let user1 = User {
        active: true,
        username: String::from("john_doe"),
        email: String::from("john.doe@example.com"),
        sign_in_count: 1,
    };

    println!("User 1: {:#?}", user1); // Use `{:#?}` for pretty debug printing

    // Accessing struct fields
    println!("User 1's email: {}", user1.email);

    // Creating an instance using the associated function (constructor)
    let mut user2 = User::new(
        String::from("jane.smith@example.com"),
        String::from("jane_smith"),
    );

    println!("User 2 before modification: {:#?}", user2);

    // Calling a mutable method
    user2.increment_sign_in_count();
    user2.increment_sign_in_count(); // Call it twice
    println!("User 2 after increment: {:#?}", user2);

    // Calling an immutable method
    println!("User 2's domain: {}", user2.get_domain());

    // Calling a method that takes ownership
    let deactivated_user2 = user2.deactivate(); // user2 is moved here and can no longer be used!
    // println!("User 2 after deactivate: {:#?}", user2); // COMPILE-TIME ERROR! user2 moved
    println!("Deactivated User 2: {:#?}", deactivated_user2);


    println!("\n--- Tuple Structs ---");
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("Black color: {:?}", black);
    println!("Origin point: {:?}", origin);

    // Accessing elements of tuple structs by index
    println!("Red component of black: {}", black.0);
    println!("Y coordinate of origin: {}", origin.1);

    // Note: `Color` and `Point` are distinct types, even if their inner types are the same.
    // let c = black.0 + origin.0; // OK, operations on inner types
    // let c: Color = origin; // COMPILE-TIME ERROR! Different types


    println!("\n--- Unit-Like Structs ---");
    let _always_true_instance = AlwaysTrue;
    println!("Unit-like struct instance: {:?}", _always_true_instance);


    println!("\n--- Enums Examples ---");

    let m1 = Message::Quit;
    let m2 = Message::Move { x: 10, y: 20 };
    let m3 = Message::Write(String::from("hello from enum"));
    let m4 = Message::ChangeColor(255, 165, 0); // Orange

    println!("Message 1: {:?}", m1);
    println!("Message 2: {:?}", m2);
    println!("Message 3: {:?}", m3);
    println!("Message 4: {:?}", m4);

    println!("\n--- Processing Messages with `match` ---");
    m1.process();
    m2.process();
    m3.process();
    m4.process();

    println!("\n--- Using `if let` with Enums ---");
    let check_quit = Message::Quit;
    let check_move = Message::Move { x: 5, y: 5 };

    if let Message::Quit = check_quit {
        println!("It was the Quit message!");
    } else {
        println!("It was NOT the Quit message.");
    }

    if let Message::Quit = check_move {
        println!("It was the Quit message!");
    } else {
        println!("It was NOT the Quit message.");
    }

    println!("Is m1 quit? {}", m1.is_quit());
    println!("Is m2 quit? {}", m2.is_quit());
}
