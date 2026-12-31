fn main () {
    // Practicing CONST :-
    practice_const();
}

fn practice_const () {
    const MAX_SEATS:u32 = 777;
    println!("The max seats are {MAX_SEATS}");

    let booked: &str = "12345";
    let booked = booked.len() as u32;

    let remaining_seats:u32 = MAX_SEATS - booked;

    println!("{booked}");
    println!("{remaining_seats}");
}