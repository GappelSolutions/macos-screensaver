pub fn run_data_type_examples() {
    // --- Scalar Types ---
    // A scalar type represents a single value. Rust has four primary scalar types:
    // integers, floating-point numbers, Booleans, and characters.

    // 1. Integers
    // Rust's integers are explicit about their size and signedness.
    // 'i' stands for signed integer, 'u' for unsigned integer.
    // Numbers indicate bits: 8, 16, 32, 64, 128.
    let _a_signed_8bit: i8 = -120; // -128 to 127
    let _an_unsigned_8bit: u8 = 250; // 0 to 255
    let _forty_two: i32 = 42; // i32 is the default integer type
    let _large_number: u64 = 1_000_000_000_000; // Underscores are ignored, improve readability

    // `isize` and `usize` are pointer-sized integers.
    // Their size depends on the architecture (32-bit or 64-bit).
    // `usize` is commonly used for indexing collections.
    let _index: usize = 0;
    let _size_of_pointer: isize = -1;

    // Integer overflow:
    // In debug mode (default `cargo run`), Rust checks for overflow and panics.
    // In release mode (`cargo run --release`), it wraps around (like C's unsigned behavior).
    // let overflow_example: u8 = 255;
    // println!("Overflow example: {}", overflow_example + 1); // This would panic in debug mode

    // 2. Floating-Point Numbers
    // `f64` is the default floating-point type (double precision)
    let _pi: f64 = 3.14159;
    let _small_float: f32 = 0.001; // Single precision

    // 3. Booleans
    // Only two possible values: `true` or `false`.
    // Used for conditional logic.
    let _is_rust_fun: bool = true;
    let _is_raining: bool = false;

    // 4. Characters
    // Rust's `char` type is 4 bytes in size and represents a Unicode Scalar Value.
    // This means it can represent a lot more than just ASCII characters (unlike C's `char`).
    // Single quotes indicate a `char` literal.
    let _letter_a: char = 'a';
    let _smiley: char = '😊'; // This is a single `char` in Rust!
    let _japanese_char: char = '字';

    println!("\n--- Scalar Types ---");
    println!("Example integer: {}", _forty_two);
    println!("Example float: {}", _pi);
    println!("Example boolean: {}", _is_rust_fun);
    println!("Example char: {}", _smiley);

    // --- Compound Types ---
    // Compound types can group multiple values into one type.

    // 1. Tuples
    // A tuple is a fixed-size, ordered list of values of different types.
    // Once declared, its size cannot change.
    let my_tuple: (i32, f64, char) = (500, 6.4, '🎉');

    // Accessing tuple elements by destructuring (unpacking)
    let (x, y, z) = my_tuple;
    println!("\n--- Tuples ---");
    println!("Tuple values: x={}, y={}, z={}", x, y, z);

    // Accessing tuple elements by index (zero-indexed)
    let _first_element = my_tuple.0;
    let _second_element = my_tuple.1;
    let _third_element = my_tuple.2;
    println!("First tuple element: {}", my_tuple.0);

    // Unit tuple: () - represents an empty tuple and is used as the return type
    // for functions that don't return any meaningful value (similar to C's `void`).
    let _unit_tuple = ();

    // 2. Arrays
    // An array is a fixed-size, ordered list of values of the *same* type.
    // Once declared, its size cannot change.
    // `[type; size]` syntax.
    let _numbers: [i32; 5] = [1, 2, 3, 4, 5];
    let _same_value_array = [3; 5]; // Array containing five 3s: [3, 3, 3, 3, 3]

    println!("\n--- Arrays ---");
    println!("First number in array: {}", _numbers[0]);
    println!("Second same value in array: {}", _same_value_array[1]);

    // Accessing out of bounds:
    // Rust will panic at runtime if you try to access an array element
    // with an index that is out of bounds. This prevents buffer overflows,
    // a common source of bugs and security vulnerabilities in C.
    // For example, this would cause a runtime panic:
    // let _out_of_bounds = _numbers[10];
    // println!("Out of bounds: {}", _out_of_bounds);
}
