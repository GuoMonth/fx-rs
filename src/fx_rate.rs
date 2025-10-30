use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;

use crate::currency_pair::CurrencyPair;

pub struct FxPrice {
    pub price: Decimal,
}

pub struct FxRate {
    pub currency_pair: CurrencyPair,
    pub tick_time: DateTime<Utc>,
    pub price: FxPrice,
}

pub struct FxRateDaily {
    pub currency_pair: CurrencyPair,
    pub date: NaiveDate,
    pub high_price: FxPrice,
    pub low_price: FxPrice,
    pub open_price: FxPrice,
    pub close_price: FxPrice,
}
