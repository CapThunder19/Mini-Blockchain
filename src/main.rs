mod core;
use core::{blockchain::Blockchain, transaction::Transaction};

fn main() {
    let mut blockchain = Blockchain::new();

    let tx1 = Transaction {
        sender: String::from("Alice"),
        receiver: String::from("Bob"),
        amount: 50,
    };

    let tx2 = Transaction {
        sender: String::from("Bob"),
        receiver: String::from("Charlie"),
        amount: 25,
    };

    blockchain.add_block(vec![tx1, tx2]);

    let tx3 = Transaction {
        sender: String::from("Charlie"),
        receiver: String::from("Dave"),
        amount: 10,
    };
    blockchain.add_block(vec![tx3]);

    println!("Blockchain valid: {}", blockchain.is_valid());
    for block in blockchain.chain.iter() {
        println!("{:#?}", block);
    }
}