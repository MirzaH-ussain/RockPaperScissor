use std::io::{self, Write};
use rand::RngExt;

fn main(){
    let mut play_again: String = String::new();
    loop{
        game();
        print!("Do you want to play again? ");
        io::stdout().flush().unwrap();
        play_again.clear();
        io::stdin()
        .read_line(&mut play_again)
        .expect("Enter either 'y' or 'n'");
        if play_again.trim().to_lowercase() != "y"{
            break;
        }
    };
    println!("Thank you for playing");
}
fn greetings(){
    println!("Welcome to Rock, Paper, and Scissor\nA game of luck.");
    println!("1.Rock\n2. Paper\n3. Scissor");
    print!("select an option: ");
    io::stdout().flush().unwrap();
}
fn generate_bot_move()-> i32{
    let mut rng = rand::rng();
    let bot_move: i32 = rng.random_range(1..3);
    bot_move
}
fn acquire_user_input()-> i32{
    let mut user_move: String = String::new();
    io::stdin()
    .read_line(&mut user_move)
    .expect("Enter a valid number");

    let user_move: i32 = user_move.trim()
                        .parse()
                        .unwrap();
    user_move
}
fn result(user_move: i32, bot_move: i32){
    /*
    1. Rock
    2. Paper
    3. Scissor
    */
    if user_move == 1 && bot_move == 1{
        draw_game("🤜", "🤛");
    }
    else if user_move == 1 && bot_move == 2{
        bot_wins("🤜", "🫲");
    }
    else if user_move == 1 && bot_move == 3{
        user_wins("🤜", "✌️");
    }
    else if user_move == 2 && bot_move == 1{
        user_wins("🫱", "🤛");
    }
    else if user_move == 2 && bot_move == 2{
        draw_game("🫱", "🫲");
    }
    else if user_move == 2 && bot_move == 3{
        bot_wins("🫱", "✌️");
    }
    else if user_move == 3 && bot_move == 1{
        bot_wins("✌️", "🤛");
    }
    else if user_move == 3 && bot_move == 2{
        user_wins("✌️", "🫲");
    }
    else{
        draw_game("✌️", "✌️");
    }
}

fn user_wins(user_move: &str, bot_move: &str){
    println!("😎: {} {} :🤖", user_move, bot_move);
    println!("😎 wins :)");
}
fn bot_wins(user_move: &str, bot_move: &str){
    println!("😎: {} {} :🤖", user_move, bot_move);
    println!("🤖 wins :(");
}
fn draw_game(user_move: &str, bot_move: &str){
    println!("😎: {} {} :🤖", user_move, bot_move);
    println!("It's a tie\n😎 == 🤖");
}
fn game(){
    greetings();
    let bot_move: i32 = generate_bot_move();
    let user_move: i32 = acquire_user_input();
    result(user_move, bot_move);
}