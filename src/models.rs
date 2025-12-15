use crate::cards::Card;
use crate::evaluator::HandRank;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerStatus {
    Active,
    Folded,
    AllIn,
    SitOut,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: usize,
    pub name: String,
    pub chips: u64,
    pub hand: Vec<Card>,
    pub current_bet: u64,
    pub status: PlayerStatus,
    pub last_action: Option<String>,
    pub best_hand: Option<HandRank>, // Calculated at showdown
}

impl Player {
    pub fn new(id: usize, name: String, chips: u64) -> Self {
        Self {
            id,
            name,
            chips,
            hand: Vec::new(),
            current_bet: 0,
            status: PlayerStatus::Active,
            last_action: None,
            best_hand: None,
        }
    }

    pub fn reset_for_round(&mut self) {
        self.hand.clear();
        self.current_bet = 0;
        self.status = PlayerStatus::Active;
        self.last_action = None;
        self.best_hand = None;
    }
}

#[derive(Debug, Clone, Default)]
pub struct Pot {
    pub total: u64,
    // Future: Side pots support could be added here
}

impl Pot {
    pub fn new() -> Self {
        Self { total: 0 }
    }

    pub fn add(&mut self, amount: u64) {
        self.total += amount;
    }
}
