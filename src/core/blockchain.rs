use super::{block::Block, transaction::Transaction};

pub struct Blockchain {
    pub chain: Vec<Block>,
    
}

impl Blockchain {
    pub fn new() -> Self {
        let genesis = Block::new(0, vec![], String::from("0"));
        Blockchain {
            chain: vec![genesis],
        }
    }

    pub fn latest_block(&self) -> &Block {
        self.chain.last().unwrap()

    }

    pub fn add_block(&mut self, transactions: Vec<Transaction>) {
        let prev = self.latest_block();
        
        let new_block = Block::new(prev.index + 1, transactions, prev.hash.clone());
        self.chain.push(new_block);
    }

    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.hash != current.calculate_hash() {
                return false;
            }

            if current.previous_hash != previous.hash {
                return false;
            }

        }
        true
    }
}