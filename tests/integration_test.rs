use vaulta_credit_matching::{MatchingEngine, CreditOrder, OrderSide};
use rust_decimal_macros::dec;

#[test]
fn test_partial_fill_and_fifo() {
    let mut engine = MatchingEngine::new();

    // 1. Setup Lenders (Asks)
    // Lender A: Cheap rate (5%), small amount (100) -> Should match FIRST (Best Rate)
    let lender_a = CreditOrder::new("lender_a".to_string(), OrderSide::Lend, dec!(100.0), dec!(0.05), 3600);
    
    // Lender B: Expensive rate (10%), large amount (1000) -> Should match SECOND
    let lender_b = CreditOrder::new("lender_b".to_string(), OrderSide::Lend, dec!(1000.0), dec!(0.10), 3600);

    engine.process_order(lender_a).unwrap();
    engine.process_order(lender_b).unwrap();

    // 2. Borrower comes in
    // Wants 500 total at up to 12% rate.
    // Expectation:
    // - Takes 100 from Lender A (Fully Fills A)
    // - Takes 400 from Lender B (Partially Fills B)
    // - Borrower is Fully Filled.
    let borrower = CreditOrder::new("borrower".to_string(), OrderSide::Borrow, dec!(500.0), dec!(0.12), 3600);
    
    let events = engine.process_order(borrower).unwrap();

    // Assertions
    assert_eq!(events.len(), 2, "Should have 2 match events");
    
    // Check Match 1 (Lender A)
    assert_eq!(events[0].amount, dec!(100.0));
    assert_eq!(events[0].rate, dec!(0.05)); // Market taker gets maker's price
    
    // Check Match 2 (Lender B)
    assert_eq!(events[1].amount, dec!(400.0));
    assert_eq!(events[1].rate, dec!(0.10));

    // In a real integration test, we would query the book to see Lender B has 600 remaining.
}
