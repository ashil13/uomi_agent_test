use wasm_bindgen::prelude::*;
use rand::seq::SliceRandom;

#[wasm_bindgen]
pub fn get_daily_quote() -> String {
    let quotes = [
        "The best way to predict the future is to create it.",
        "Small steps every day lead to big results.",
        "Stay positive, work hard, make it happen.",
        "Dream big and dare to fail.",
        "Believe you can and you're halfway there.",
    ];

    let mut rng = rand::thread_rng();
    quotes.choose(&mut rng).unwrap().to_string()
}