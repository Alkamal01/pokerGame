use crate::cards::{Card, Rank};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandCategory {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
    RoyalFlush,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandRank {
    pub category: HandCategory,
    // Tie-breakers: significant ranks first, then kickers
    pub ranks: Vec<Rank>,
}

impl PartialOrd for HandRank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HandRank {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.category.cmp(&other.category) {
            Ordering::Equal => self.ranks.cmp(&other.ranks),
            other => other,
        }
    }
}

pub fn evaluate_hand(cards: &[Card]) -> HandRank {
    if cards.len() != 5 {
        // For this implementation, we assume 5 cards are passed to evaluation.
        // In a real Texas Holdem game, we pick the best 5 out of 7.
        // I will assume the caller does the 7-choose-5 combination logic or we implement it here?
        // For simplicity initially, let's assume we implement `best_hand` that takes 5+ cards.
        panic!("Evaluator expects exactly 5 cards for now");
    }

    let mut cards = cards.to_vec();
    cards.sort_by(|a, b| b.rank.cmp(&a.rank)); // Sort descending by rank

    let flush = is_flush(&cards);
    let straight = is_straight(&cards);

    if flush && straight {
        if cards[0].rank == Rank::Ace && cards[4].rank == Rank::Ten {
            return HandRank { category: HandCategory::RoyalFlush, ranks: vec![] };
        }
        return HandRank { category: HandCategory::StraightFlush, ranks: vec![cards[0].rank] };
    }

    if let Some((four, kicker)) = is_four_of_a_kind(&cards) {
        return HandRank { category: HandCategory::FourOfAKind, ranks: vec![four, kicker] };
    }

    if let Some((three, two)) = is_full_house(&cards) {
        return HandRank { category: HandCategory::FullHouse, ranks: vec![three, two] };
    }

    if flush {
        return HandRank { category: HandCategory::Flush, ranks: cards.iter().map(|c| c.rank).collect() };
    }

    if straight {
         // Handle 5-high straight (A, 5, 4, 3, 2)
         // Since we sorted descending, it would be Ace, 5, 4, 3, 2 if strict rank, but A is 14.
         // Wait, if it's A, 5, 4, 3, 2, my sort puts A first.
         // A straight check needs to handle this special case.
         // For A-5 straight, the highest rank for comparison is 5.
         if cards[0].rank == Rank::Ace && cards[1].rank == Rank::Five {
             return HandRank { category: HandCategory::Straight, ranks: vec![Rank::Five] };
         }
        return HandRank { category: HandCategory::Straight, ranks: vec![cards[0].rank] };
    }

    if let Some((three, kickers)) = is_three_of_a_kind(&cards) {
        return HandRank { category: HandCategory::ThreeOfAKind, ranks: vec![three, kickers[0], kickers[1]] };
    }

    if let Some((pair1, pair2, kicker)) = is_two_pair(&cards) {
        return HandRank { category: HandCategory::TwoPair, ranks: vec![pair1, pair2, kicker] };
    }

    if let Some((pair, kickers)) = is_one_pair(&cards) {
        let mut ranks = vec![pair];
        ranks.extend(kickers);
        return HandRank { category: HandCategory::OnePair, ranks };
    }

    HandRank { category: HandCategory::HighCard, ranks: cards.iter().map(|c| c.rank).collect() }
}

// Helpers
fn is_flush(cards: &[Card]) -> bool {
    let suit = cards[0].suit;
    cards.iter().all(|c| c.suit == suit)
}

fn is_straight(cards: &[Card]) -> bool {
    // Normal straight
    let mut normal = true;
    for i in 0..cards.len()-1 {
        if cards[i].rank as u8 != cards[i+1].rank as u8 + 1 {
            normal = false;
            break;
        }
    }
    if normal { return true; }

    // Wheel straight: A, 5, 4, 3, 2
    if cards.len() == 5 
        && cards[0].rank == Rank::Ace 
        && cards[1].rank == Rank::Five 
        && cards[2].rank == Rank::Four 
        && cards[3].rank == Rank::Three 
        && cards[4].rank == Rank::Two {
        return true;
    }
    false
}

fn get_counts(cards: &[Card]) -> HashMap<Rank, usize> {
    let mut counts = HashMap::new();
    for card in cards {
        *counts.entry(card.rank).or_insert(0) += 1;
    }
    counts
}

fn is_four_of_a_kind(cards: &[Card]) -> Option<(Rank, Rank)> {
    let counts = get_counts(cards);
    let mut four = None;
    let mut kicker = None;
    for (rank, count) in counts {
        if count == 4 { four = Some(rank); }
        else if count == 1 { kicker = Some(rank); }
    }
    if let (Some(f), Some(k)) = (four, kicker) {
        Some((f, k))
    } else {
        None
    }
}

fn is_full_house(cards: &[Card]) -> Option<(Rank, Rank)> {
    let counts = get_counts(cards);
    let mut three = None;
    let mut two = None;
    for (rank, count) in counts {
        if count == 3 { three = Some(rank); }
        else if count == 2 { two = Some(rank); }
    }
    if let (Some(t), Some(tw)) = (three, two) {
        Some((t, tw))
    } else {
        None
    }
}

fn is_three_of_a_kind(cards: &[Card]) -> Option<(Rank, Vec<Rank>)> {
    let counts = get_counts(cards);
    let mut three = None;
    let mut kickers = Vec::new();
    for (&rank, &count) in &counts {
        if count == 3 { three = Some(rank); }
    }
    // Collect kickers
    if three.is_some() {
        for card in cards {
            if Some(card.rank) != three {
                kickers.push(card.rank);
            }
        }
        return Some((three.unwrap(), kickers));
    }
    None
}

fn is_two_pair(cards: &[Card]) -> Option<(Rank, Rank, Rank)> {
    let counts = get_counts(cards);
    let mut pairs = Vec::new();
    let mut kicker = None;
    for (rank, count) in counts {
        if count == 2 { pairs.push(rank); }
        else if count == 1 { kicker = Some(rank); }
    }
    if pairs.len() == 2 && kicker.is_some() {
        pairs.sort_by(|a, b| b.cmp(a)); // Descending
        Some((pairs[0], pairs[1], kicker.unwrap()))
    } else {
        None
    }
}

fn is_one_pair(cards: &[Card]) -> Option<(Rank, Vec<Rank>)> {
     let counts = get_counts(cards);
     let mut pair = None;
     let mut kickers = Vec::new();
     for (&rank, &count) in &counts {
         if count == 2 { pair = Some(rank); }
     }
     if pair.is_some() {
         for card in cards {
             if Some(card.rank) != pair {
                 kickers.push(card.rank);
             }
         }
         return Some((pair.unwrap(), kickers));
     }
     None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{Suit, Rank};

    fn card(rank: Rank, suit: Suit) -> Card {
        Card { rank, suit }
    }

    #[test]
    fn test_royal_flush() {
        let cards = vec![
            card(Rank::Ace, Suit::Spades),
            card(Rank::King, Suit::Spades),
            card(Rank::Queen, Suit::Spades),
            card(Rank::Jack, Suit::Spades),
            card(Rank::Ten, Suit::Spades),
        ];
        let rank = evaluate_hand(&cards);
        assert_eq!(rank.category, HandCategory::RoyalFlush);
    }

    #[test]
    fn test_straight_flush() {
        let cards = vec![
            card(Rank::Nine, Suit::Hearts),
            card(Rank::Eight, Suit::Hearts),
            card(Rank::Seven, Suit::Hearts),
            card(Rank::Six, Suit::Hearts),
            card(Rank::Five, Suit::Hearts),
        ];
        let rank = evaluate_hand(&cards);
        assert_eq!(rank.category, HandCategory::StraightFlush);
        assert_eq!(rank.ranks[0], Rank::Nine);
    }
    
    #[test]
    fn test_four_of_a_kind() {
        let cards = vec![
            card(Rank::Ace, Suit::Spades),
            card(Rank::Ace, Suit::Hearts),
            card(Rank::Ace, Suit::Clubs),
            card(Rank::Ace, Suit::Diamonds),
            card(Rank::King, Suit::Spades),
        ];
        let rank = evaluate_hand(&cards);
        assert_eq!(rank.category, HandCategory::FourOfAKind);
        assert_eq!(rank.ranks[0], Rank::Ace);
        assert_eq!(rank.ranks[1], Rank::King);
    }

    #[test]
    fn test_wheel_straight() {
        // A, 2, 3, 4, 5
        let cards = vec![
            card(Rank::Ace, Suit::Spades),
            card(Rank::Two, Suit::Hearts),
            card(Rank::Three, Suit::Clubs),
            card(Rank::Four, Suit::Diamonds),
            card(Rank::Five, Suit::Spades),
        ];
        let rank = evaluate_hand(&cards);
        assert_eq!(rank.category, HandCategory::Straight);
        assert_eq!(rank.ranks[0], Rank::Five); // 5-high straight
    }

    #[test]
    fn test_comparison() {
        let flush = HandRank { category: HandCategory::Flush, ranks: vec![Rank::Ace] };
        let straight = HandRank { category: HandCategory::Straight, ranks: vec![Rank::King] };
        assert!(flush > straight);
        
        let pair_aces = HandRank { category: HandCategory::OnePair, ranks: vec![Rank::Ace, Rank::King, Rank::Queen, Rank::Jack] };
        let pair_kings = HandRank { category: HandCategory::OnePair, ranks: vec![Rank::King, Rank::Ace, Rank::Queen, Rank::Jack] };
        assert!(pair_aces > pair_kings);
    }
}
