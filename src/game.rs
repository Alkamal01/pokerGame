use crate::cards::{Card, Deck};
use crate::models::{Player, PlayerStatus, Pot};
use crate::evaluator::{evaluate_hand, HandRank};

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum GamePhase {
    PreFlop,
    Flop,
    Turn,
    River,
    Showdown,
    GameOver,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Fold,
    Check,
    Call,
    Raise(u64), // Amount to raise TO (total bet) or BY? Typically "raise to". Let's say "raise to".
}

pub struct Game {
    pub players: Vec<Player>,
    pub deck: Deck,
    pub pot: Pot,
    pub board: Vec<Card>,
    pub phase: GamePhase,
    pub dealer_idx: usize,
    pub current_player_idx: usize,
    pub current_high_bet: u64,
    pub min_raise: u64,
    pub small_blind: u64,
    pub big_blind: u64,
    pub active_player_count: usize,
}

impl Game {
    pub fn new(player_names: Vec<String>, starting_chips: u64, small_blind: u64) -> Self {
        let players = player_names
            .into_iter()
            .enumerate()
            .map(|(i, name)| Player::new(i, name, starting_chips))
            .collect();

        Game {
            players,
            deck: Deck::default(),
            pot: Pot::new(),
            board: Vec::new(),
            phase: GamePhase::GameOver, // Start in GameOver, need to call start_round
            dealer_idx: 0,
            current_player_idx: 0,
            current_high_bet: 0,
            min_raise: small_blind * 2,
            small_blind,
            big_blind: small_blind * 2,
            active_player_count: 0,
        }
    }

    pub fn start_round(&mut self) {
        // Reset state
        self.deck = Deck::default(); // Reshuffles
        self.pot = Pot::new();
        self.board.clear();
        self.phase = GamePhase::PreFlop;
        self.current_high_bet = 0;
        self.min_raise = self.big_blind;

        // Rotate dealer
        self.dealer_idx = (self.dealer_idx + 1) % self.players.len();
        
        let num_players = self.players.len();
        self.active_player_count = num_players;

        for player in &mut self.players {
            player.reset_for_round();
            if player.chips == 0 {
                 player.status = PlayerStatus::SitOut;
                 self.active_player_count -= 1;
            }
        }
        
        // Deal hole cards
        for _ in 0..2 {
            for i in 0..num_players {
                 // Start left of dealer? Usually deal starts left of button.
                 let p_idx = (self.dealer_idx + 1 + i) % num_players;
                 if self.players[p_idx].status != PlayerStatus::SitOut {
                     if let Some(card) = self.deck.deal() {
                         self.players[p_idx].hand.push(card);
                     }
                 }
            }
        }

        // Blinds
        let sb_idx = (self.dealer_idx + 1) % num_players;
        let bb_idx = (self.dealer_idx + 2) % num_players;
        
        self.post_blind(sb_idx, self.small_blind);
        self.post_blind(bb_idx, self.big_blind);
        
        // Action starts left of BB preflop
        self.current_player_idx = (bb_idx + 1) % num_players;
        
        // Verify next player is valid
        self.ensure_active_player();
    }

    fn post_blind(&mut self, player_idx: usize, amount: u64) {
        let player = &mut self.players[player_idx];
        let bet = std::cmp::min(player.chips, amount);
        player.chips -= bet;
        player.current_bet = bet;
        self.pot.add(bet);
        if bet > self.current_high_bet {
            self.current_high_bet = bet;
        }
    }

    pub fn process_action(&mut self, action: Action) -> Result<(), String> {
        let p_idx = self.current_player_idx;
        let player = &self.players[p_idx];

        match action {
            Action::Fold => {
                self.players[p_idx].status = PlayerStatus::Folded;
                self.players[p_idx].last_action = Some("Fold".to_string());
                self.active_player_count -= 1;
            },
            Action::Check => {
                if player.current_bet < self.current_high_bet {
                    return Err("Cannot check, must call current bet".to_string());
                }
                self.players[p_idx].last_action = Some("Check".to_string());
            },
            Action::Call => {
                let call_amount = self.current_high_bet - player.current_bet;
                if call_amount > player.chips {
                    // All-in
                     let actual = player.chips;
                     self.players[p_idx].chips = 0;
                     self.players[p_idx].current_bet += actual;
                     self.pot.add(actual);
                     self.players[p_idx].status = PlayerStatus::AllIn;
                     self.players[p_idx].last_action = Some("Call (All-In)".to_string());
                } else {
                    self.players[p_idx].chips -= call_amount;
                    self.players[p_idx].current_bet += call_amount;
                    self.pot.add(call_amount);
                    self.players[p_idx].last_action = Some("Call".to_string());
                }
            },
            Action::Raise(total_bet) => {
                if total_bet < self.current_high_bet + self.min_raise && total_bet != player.chips + player.current_bet {
                     // Exception for all-in raise
                     if total_bet < player.chips + player.current_bet {
                         return Err(format!("Raise too small. Min total bet: {}", self.current_high_bet + self.min_raise));
                     }
                }
                if total_bet <= self.current_high_bet {
                     return Err("Raise must be greater than current high bet".to_string());
                }
                
                let added = total_bet - player.current_bet;
                if added > player.chips {
                    return Err("Not enough chips".to_string());
                }
                
                self.min_raise = total_bet - self.current_high_bet; // Raise amount
                self.current_high_bet = total_bet;
                
                self.players[p_idx].chips -= added;
                self.players[p_idx].current_bet = total_bet;
                self.pot.add(added);
                self.players[p_idx].last_action = Some(format!("Raise to {}", total_bet));
            }
        }
        
        // Move to next player
        self.advance_turn();
        Ok(())
    }

    fn advance_turn(&mut self) {
        if self.active_player_count == 1 {
            // Everyone folded except one
            self.resolve_winner_pre_showdown();
            return;
        }

        // Check if betting round is over
        // Round over if all active players have acted and their bets match high bet (or are all-in)
        // Simplification: We need to track if everyone acted.
        // For CLI MVP: Let's manually check if we circuited back functionality or logic.
        // Doing basic rotation first:
        
        // Logic: if everyone checked or called match, next phase.
        // But we need to handle "everyone acted".
        // Let's implement a simple check:
        // iterate all active players. If any has current_bet != high_bet (and not AllIn), round continues.
        // Also if anyone hasn't acted this street?
        // Let's assume process_action moves us forward.
        
        // Simple rotation:
        let mut next = (self.current_player_idx + 1) % self.players.len();
        while self.players[next].status == PlayerStatus::Folded || self.players[next].status == PlayerStatus::SitOut || self.players[next].status == PlayerStatus::AllIn {
             next = (next + 1) % self.players.len();
             if next == self.current_player_idx {
                 // Everyone else is all-in or folded?
                 // Should deal remaining cards and showdown.
                 self.run_to_showdown();
                 return;
             }
        }
        
        // Check if round should end?
        // If the next player has already matched the bet and acted?
        // This logic is tricky. For MVP, I'll rely on an external signal or just a heuristic:
        // If next player's current bet == high bet AND they have acted?
        // "Acted" needs a flag. I used `last_action` but that persists.
        // I will assume the `Game` user (CLI) drives this or I implement `round_complete_check`.
        
        self.current_player_idx = next;
    }
    
    // Very simplified next phase logic to be called manually or if round complete
    pub fn next_phase(&mut self) {
        // Collect bets to pot (already done incrementally, but reset current bets)
        for p in &mut self.players {
            p.current_bet = 0;
            p.last_action = None; // Reset acting flag
        }
        self.current_high_bet = 0;
        self.min_raise = self.big_blind; // Reset min raise? usually big blind.

        match self.phase {
            GamePhase::PreFlop => {
                self.deal_community(3);
                self.phase = GamePhase::Flop;
            },
            GamePhase::Flop => {
                self.deal_community(1);
                self.phase = GamePhase::Turn;
            },
            GamePhase::Turn => {
                self.deal_community(1);
                self.phase = GamePhase::River;
            },
            GamePhase::River => {
                self.phase = GamePhase::Showdown;
                self.resolve_showdown();
            },
            _ => {}
        }
        
        // Reset active player to left of dealer
         let num_players = self.players.len();
         self.current_player_idx = (self.dealer_idx + 1) % num_players;
         self.ensure_active_player();
    }
    
    fn deal_community(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(c) = self.deck.deal() {
                self.board.push(c);
            }
        }
    }
    
    fn ensure_active_player(&mut self) {
         while self.players[self.current_player_idx].status != PlayerStatus::Active {
             self.current_player_idx = (self.current_player_idx + 1) % self.players.len();
         }
    }

    fn resolve_winner_pre_showdown(&mut self) {
        // Find the one remaining player
        let winner_idx = self.players.iter().position(|p| p.status != PlayerStatus::Folded && p.status != PlayerStatus::SitOut).unwrap();
        // Give pot
        self.players[winner_idx].chips += self.pot.total;
        println!("{} wins {} chips (everyone else folded)", self.players[winner_idx].name, self.pot.total);
        self.phase = GamePhase::GameOver;
    }
    
    fn run_to_showdown(&mut self) {
        while self.phase != GamePhase::Showdown && self.phase != GamePhase::GameOver {
            self.next_phase();
        }
    }

    fn resolve_showdown(&mut self) {
        // Evaluate all meaningful hands
        let mut best_hands: Vec<(usize, HandRank)> = Vec::new();
        
        for p in &mut self.players {
            if p.status == PlayerStatus::Active || p.status == PlayerStatus::AllIn {
                let mut all_cards = p.hand.clone();
                all_cards.extend(self.board.clone());
                // Evaluate all 5-card combos (basic approach: just take first 5? NO, need best 5)
                // Since I implemented evaluate_hand for "5 cards", I need to find the best 5 of 7.
                // Combinatorics: 7 choose 5 is 21 combinations. Small enough.
                let best = Self::find_best_hand(&all_cards);
                p.best_hand = Some(best.clone());
                best_hands.push((p.id, best));
            }
        }
        
        best_hands.sort_by(|a, b| b.1.cmp(&a.1)); // Sort best first (Descending)
        
        if best_hands.is_empty() { return; }
        
        // Handle ties (split pot)
        let best_rank = &best_hands[0].1;
        let winners: Vec<usize> = best_hands.iter()
            .take_while(|x| x.1 == *best_rank)
            .map(|x| x.0)
            .collect();
            
        let split_amount = self.pot.total / winners.len() as u64;
        for &w_id in &winners {
            // Find player index by id (assuming id matches index for simplicity in this vector, but robust way:)
            if let Some(p) = self.players.iter_mut().find(|p| p.id == w_id) {
                p.chips += split_amount;
                println!("{} wins {} with {:?}", p.name, split_amount, best_rank.category);
            }
        }
        self.phase = GamePhase::GameOver;
    }
    
    fn find_best_hand(cards: &[Card]) -> HandRank {
        // 7 choose 5
        let mut best: Option<HandRank> = None;
        
        // Brute force combinatorics
        // indexes: 0..7
        
        // 7 is small.
        let combos = combinations(cards, 5);
        for combo in combos {
            let rank = evaluate_hand(&combo);
            if best.is_none() || rank > best.clone().unwrap() {
                best = Some(rank);
            }
        }
        best.unwrap()
    }
}

// Helper for combinations
fn combinations(cards: &[Card], k: usize) -> Vec<Vec<Card>> {
    let mut result = Vec::new();
    let n = cards.len();
    if k > n { return result; }
    
    let mut indices: Vec<usize> = (0..k).collect();
    loop {
        let mut combo = Vec::new();
        for &i in &indices {
            combo.push(cards[i]);
        }
        result.push(combo);
        
        let mut i = k - 1;
        while i < k { // i >= 0 check via usize wrap avoidance (but k > 0)
            if indices[i] < n - k + i {
                 break;
            }
            if i == 0 { return result; }
            i -= 1;
        }
        indices[i] += 1;
        for j in i+1..k {
            indices[j] = indices[j-1] + 1;
        }
    }
}
