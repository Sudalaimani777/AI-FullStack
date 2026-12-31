fn main () {
    order_receipt();
}

fn order_receipt () {
    const CURRENCY:char = '$';
    const TAX_RATE:f64 = 0.085;

    let order_info:(&str, u32, bool) = ("Bala", 3, true);

    // Tuples :-
    let (customer_name, item_count, is_express) = order_info;

    // Array :-
    let prices:[f64; 3] = [37.54, 12.45, 80.45];

    // Mutable Calculation :-
    let mut subtotal: f64 = prices[0] + prices[1] + prices[2];
    subtotal = subtotal + 4.99;

    let total = subtotal + (subtotal * TAX_RATE);
    let avg_per_item = total / (item_count as f64);

    // Printing :-
    println!("The customer name is {customer_name}, the item count is {item_count} and the customer is {is_express}");
    println!("The price is {prices:?}");
    println!("The subtotal is {CURRENCY} {subtotal:.2}");
    println!("The total is {CURRENCY} {total:.2}");
    println!("The avg per item is {CURRENCY} {avg_per_item:.2}");

    let total = total as u32;

    println!("The total is {total}");
}