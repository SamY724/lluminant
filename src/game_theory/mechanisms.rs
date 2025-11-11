use crate::core::types::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionMechanism {
    pub auction_type: AuctionType,
    pub reserve_price: Option<f32>,
    pub bidding_rules: BiddingRules,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuctionType {
    English,
    Dutch,
    SealedBidFirstPrice,
    SealedBidSecondPrice,
    Combinatorial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiddingRules {
    pub min_increment: f32,
    pub max_bid: Option<f32>,
    pub time_limit: Option<u64>,
}

impl AuctionMechanism {
    pub fn new(auction_type: AuctionType) -> Self {
        Self {
            auction_type,
            reserve_price: None,
            bidding_rules: BiddingRules {
                min_increment: 1.0,
                max_bid: None,
                time_limit: None,
            },
        }
    }

    pub fn run_auction(&self, _bids: &[f32]) -> AuctionResult {
        todo!("Implement auction execution")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionResult {
    pub winner: Option<usize>,
    pub winning_bid: Option<f32>,
    pub final_price: f32,
    pub revenue: f32,
}
