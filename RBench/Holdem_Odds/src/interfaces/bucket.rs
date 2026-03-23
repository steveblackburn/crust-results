use crate::cards::Card;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bucket {
    pub cards: [Option<Card>; 4],
    pub count: usize,
}
impl Bucket {
    pub fn new() -> Self {
        Bucket {
            cards: [None; 4],
            count: 0,
        }
    }
    pub fn add(&mut self, card: Card) {
        if self.count < 4 {
            self.cards[self.count] = Some(card);
            self.count += 1;
        }
    }
}
pub fn bucket_add(bucket: &mut Bucket, card: &Card) {
    bucket.add(*card);
}