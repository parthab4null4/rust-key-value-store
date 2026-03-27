use std::collections::HashMap;

fn main() {
    let mut almirah = HashMap::new();

    almirah.insert(String::from("Almirah_one"), 49999);
    almirah.insert(String::from("Almirah_two"), 55000);

    let almirah_price = String::from("Almirah_one");


    match almirah.get(&almirah_price) {
        Some(almirah) => println!("The {} price is: {}", almirah_price, almirah),
        None => println!("'{}' price not found.", almirah_price),
    }

    if let Some(almirah) = almirah.get(&almirah_price) {
        println!("First almirah price is:{}", almirah);
    }
}


    

