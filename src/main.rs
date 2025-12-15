mod cards;
mod evaluator;
mod models;
mod game;

use std::io::{self, Write};
use game::{Game, GamePhase, Action};


fn main() {
    println!("Welcome to Rusty Poker!");
    
    // Initial Setup
    let players = vec![
        "Alice".to_string(),
        "Bob".to_string(),
        "Charlie".to_string(),
    ];
    let starting_chips = 1000;
    let small_blind = 10;
    
    let mut game = Game::new(players, starting_chips, small_blind);
    
    loop {
        println!("\n--- Standard Round ---");
        game.start_round();
        
        while game.phase != GamePhase::GameOver {
            print_game_state(&game);
            
            // In a real app, we'd check if we need to auto-advance
            // For this CLI, we ask the current player for input
            
            let p_idx = game.current_player_idx;
            let player_name = game.players[p_idx].name.clone();
            let current_bet = game.players[p_idx].current_bet;
            let call_amount = game.current_high_bet.saturating_sub(current_bet);
            
            println!("\n{}'s turn. Chips: {}. Current Bet: {}. To Call: {}", 
                player_name, game.players[p_idx].chips, current_bet, call_amount);
            
            println!("Options: (f)old, (c)heck/call, (r)aise <amount>");
            print!("> ");
            io::stdout().flush().unwrap();
            
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            let action = if input == "f" {
                Action::Fold
            } else if input == "c" {
                if call_amount == 0 { Action::Check } else { Action::Call }
            } else if input.starts_with("r") {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() > 1 {
                    if let Ok(amt) = parts[1].parse::<u64>() {
                         Action::Raise(amt)
                    } else {
                        println!("Invalid raise amount");
                        continue;
                    }
                } else {
                    println!("Please specify raise amount (total bet)");
                    continue;
                }
            } else {
                println!("Unknown command");
                continue;
            };
            
            match game.process_action(action) {
                Ok(_) => {
                    // Action successful.
                    // Check if we need to advance phase manually for this simple loop
                    // Our simple game loop doesn't auto-detect "round end" perfectly inside process_action
                    // to facilitate this manual CLI driving.
                    // A real loop would be smarter.
                    // Let's rely on a visual check or a simple prompt to advance? 
                    // No, that's annoying.
                    
                    // Simple hack: if current player index went back to dealer+1 or something?
                    // Let's implement a 'try_advance_phase' or just check logic here.
                    // If everyone active has bet == high_bet and acted?
                    
                    if is_betting_round_over(&game) {
                         println!("\n>>> Betting round match. Moving to next phase.");
                         game.next_phase();
                    }
                },
                Err(e) => println!("Error: {}", e),
            }
        }
        
        println!("\nRound Over!");
        for p in &game.players {
            println!("{}: {} chips", p.name, p.chips);
        }
        
        println!("\nPlay another round? (y/n)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() != "y" {
            break;
        }
    }
}

fn print_game_state(game: &Game) {
    println!("\nBoard: {:?}", game.board);
    println!("Pot: {}", game.pot.total);
    println!("Phase: {:?}", game.phase);
}

fn is_betting_round_over(game: &Game) -> bool {
    // Round is over if all active players match the high bet
    // AND we aren't in the middle of a raise war (everyone acted at least once?)
    // This is the tricky part.
    // Simplest heuristic for this CLI:
    // If process_action just moved to the first player again?
    // No.
    
    // We check:
    // 1. All active players (not folded/allin) have current_bet == high_bet
    // 2. All active players have `last_action` != None (implies they acted this phase)
    // Note: next_phase clears last_action and current_bet.
    
    let active_players: Vec<&crate::models::Player> = game.players.iter()
        .filter(|p| p.status == crate::models::PlayerStatus::Active)
        .collect();
        
    if active_players.is_empty() { return true; } // Should trigger end of game
    
    let all_matched = active_players.iter().all(|p| p.current_bet == game.current_high_bet);
    let all_acted = active_players.iter().all(|p| p.last_action.is_some());
    
    all_matched && all_acted
}
