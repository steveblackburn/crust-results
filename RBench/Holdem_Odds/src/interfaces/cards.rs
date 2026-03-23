pub const RANKS_PER_DECK: usize = 13;
pub const SUITS_PER_DECK: usize = 4;
pub const RANK_CHARS: &str = "23456789TJQKA";
pub const SUIT_CHARS: &str = "cdhs";
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Copy, Clone)]
pub enum Suit {
    InvalidSuit,
    Club,
    Diamond,
    Heart,
    Spade,
}
#[derive(Debug, PartialEq, Eq, Copy, Clone, PartialOrd, Ord)]
pub enum Rank {
    InvalidRank,
    Deuce,
    Trey,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}
impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Self {
        let card = Card { rank, suit };
        if card.is_valid() {
            card
        } else {
            Card { rank: Rank::InvalidRank, suit: Suit::InvalidSuit }
        }
    }
    pub fn from_string(s: &str) -> Card {
        if s.len() != 2 {
            Card { rank: Rank::InvalidRank, suit: Suit::InvalidSuit }
        } else {
            let mut chars = s.chars();
            Card::from_chars(chars.next().unwrap(), chars.next().unwrap())
        }
    }
    pub fn from_chars(rank: char, suit: char) -> Card {
        Card::new(Rank::from_char(rank), Suit::from_char(suit))
    }
    pub fn is_valid(&self) -> bool {
        self.rank >= Rank::Deuce && self.rank <= Rank::Ace &&
        self.suit >= Suit::Club && self.suit <= Suit::Spade
    }
    pub fn to_string(&self) -> String {
        if !self.is_valid() {
            "--".to_string()
        } else {
            let r_idx = self.rank as usize - 1;
            let s_idx = self.suit as usize - 1;
            format!("{}{}", &RANK_CHARS[r_idx..r_idx+1], &SUIT_CHARS[s_idx..s_idx+1])
        }
    }
}
impl Rank {
    pub fn from_char(c: char) -> Rank {
        char_to_rank(c)
    }
    pub fn to_char(&self) -> char {
        if *self == Rank::InvalidRank {
            '-'
        } else {
            RANK_CHARS.chars().nth(*self as usize - 1).unwrap_or('-')
        }
    }
}
impl Suit {
    pub fn from_char(c: char) -> Suit {
        char_to_suit(c)
    }
    pub fn to_char(&self) -> char {
        if *self == Suit::InvalidSuit {
            '-'
        } else {
            SUIT_CHARS.chars().nth(*self as usize - 1).unwrap_or('-')
        }
    }
}
pub fn index_of(c: char, chars: &str) -> Option<usize> {
    chars.find(c).map(|i| i + 1)
}
pub fn char_to_rank(c: char) -> Rank {
    match c {
        '2' => Rank::Deuce, '3' => Rank::Trey, '4' => Rank::Four, '5' => Rank::Five,
        '6' => Rank::Six, '7' => Rank::Seven, '8' => Rank::Eight, '9' => Rank::Nine,
        'T' => Rank::Ten, 'J' => Rank::Jack, 'Q' => Rank::Queen, 'K' => Rank::King, 'A' => Rank::Ace,
        _ => Rank::InvalidRank,
    }
}
pub fn char_to_suit(c: char) -> Suit {
    match c {
        'c' => Suit::Club, 'd' => Suit::Diamond, 'h' => Suit::Heart, 's' => Suit::Spade,
        _ => Suit::InvalidSuit,
    }
}
pub fn new_card_from_chars(rank: char, suit: char) -> Card {
    Card::from_chars(rank, suit)
}
pub fn card_compare(card1: &Card, card2: &Card) -> i32 {
    (card1.rank as i32) - (card2.rank as i32)
}
pub fn card_equal(card1: &Card, card2: &Card) -> bool {
    card1.rank == card2.rank && card1.suit == card2.suit
}
pub fn card_swap(card1: &mut Card, card2: &mut Card) {
    std::mem::swap(card1, card2);
}