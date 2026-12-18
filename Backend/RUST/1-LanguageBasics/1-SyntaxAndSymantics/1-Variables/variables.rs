
fn main () {
    // Variables :-
    println!("Variables :-");
    immutable_variables();
    mutable_variables();
    constant_variables();
    shadowing_variables();
    shd_ex();

    // Data Types :-
    println!("----- Scalar Types");
    scalar_type();
    compound_type();
}

// Immutable Variables :-
fn immutable_variables(){
    println!("Immutable Variables :-");
    let a = 10;
    println!("The value of a is {a}");
}

//Mutable variables:-
fn mutable_variables(){
    println!("Mutable Variables :-");
    let mut b = 40;
    println!("The initial mutable value is {b}");
    b = 33;
    println!("The value was changed from 40 to {b}");
}

// Constant Variables :-
fn constant_variables(){
    println!("Constant Variables :-");
    const TOTAL_HOURS: u32 = 24;
    println!("The total hours per day is {TOTAL_HOURS}");
}

// Shadowing :-
fn shadowing_variables(){
    println!("Shadowing Variable");
    let shd_one = "Hi";
    println!("Before Shadowing -> {shd_one}");
    let shd_one = "Bye";
    println!("After Shadowing -> {shd_one}");
}

// Example for Shadowing :-
fn shd_ex(){
    let x = 10;
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of inner x is {x}");
    }
    println!("The value of outer x is {x}");
}

// Data Types :-
fn scalar_type () {
    println!("-----Data Types-----");
    println!("----- 1)Number-----");
    let num: u32 = 40;
    println!("The number is {num}");

    // Float :-
    println!("----- 2)Float -----");
    const PIE_VALUE: f64 = 3.14;
    println!("Float -> {PIE_VALUE}");

    // Boolean :-
    println!("----- 3)Boolean -----");
    
    let score_run: bool = true;
    println!("Did he scored runs ? -> {score_run}");

    // Single Character :-
    const SINGLE_CHAR: char = 'M';
    println!("Single Character -> {SINGLE_CHAR}");

    // Multi Characters :-
    const DEEPEST_SEA: &str = "Mariana Trench";
    println!("The deepest sea in the world is -> {DEEPEST_SEA}");
}

// Compound Types :-
fn compound_type () {
    println!("---- Compound Types ----");
    println!("1)Tuples :-");
    let user: (&str, u32, f64, bool, char) = ("Dhoni", 7, 77.77, true, 'M');
    println!(
        "The user name is {}, his jersey number is {}. Then the remaining values are {}, {}, {}",
        user.0, user.1, user.2, user.3, user.4
    );

    // Destructuring the Tuples :-
    let (name, jersey, average, active, gender) = user;
    println!(
        "The name is {name}, the jersey is {jersey} and his average is {average}. He is in active {active} and his gender was a {gender}"
    );

    // Arrays :-
    println!("---- 2)Arrays :- ----");
    const DAYS: [&str; 7] = ["Mon", "Tues", "Wed", "Thurs", "Fri", "Sat", "Sun"];
    println!("The total number of days in a week is {}", DAYS.len());
    println!("The first day of the week is {}", DAYS[0]);
    println!("Method One :- The days in a week are {}, {}, {}, {}, {}, {}, {}", DAYS[0], DAYS[1], DAYS[2], DAYS[3], DAYS[4], DAYS[5], DAYS[6]); //Method One
    println!("Method Two :- The days in a week are {DAYS:?}");
}