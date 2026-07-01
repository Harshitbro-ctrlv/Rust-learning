use rand::prelude::*;
use std::io;
fn main() {
    let guess_list = ["mango", "banana", "apple", "orange", "guava"];
    let mut rng = rand::rng();

    let index = rng.random_range(0..guess_list.len());
    let guessed_fruit = guess_list[index];
    let mut input = String::new();
    loop {
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let fruit_selected = input.trim().to_lowercase();
                println!("fruit_selected:{}", fruit_selected);

                if !guess_list.contains(&fruit_selected.as_str()) {
                    println!("Fruit entered was not found!");
                    input.clear();
                    continue;
                }

                if guess_checker(&fruit_selected, guessed_fruit) {
                    println!("You are Winner");
                    break;
                } else {
                    println!("Retry");
                    input.clear();
                }
            }
            Err(error) => {
                println!("Error:{}", error);
            }
        }
    }
}

fn guess_checker(fruit_selected:&str, random_selected:&str)->bool{
    return fruit_selected == random_selected;
}
