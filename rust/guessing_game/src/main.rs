extern crate rand;
use std::cmp::Ordering;
use std::io;
use rand::prelude::*;

fn main() {
    println!("Guess the number! ");
    let secret_num = rand::rng().random_range(1..=100);
    // println!("Secret number is {}", secret_num);
    loop{
        let mut guess = String::new();
        println!("Please input your guess");
        io::stdin().read_line(&mut guess).expect("Failed to read line");
        println!("You guessed: {}", guess);
        let guess: u32 = match guess.trim().parse() {
            Ok(num)=> num,
            Err(_)=> continue,
        };
        match guess.cmp(&secret_num){
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {println!("You win!"); break;}
        }
    
    }
}
