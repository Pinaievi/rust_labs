use crate::database::{Car, Customer, SaleRecord};
use crate::products::{CashDeal, CreditDeal, Deal, InstallmentDeal};

pub trait DealCreator {
    fn create_deal(&self) -> Box<dyn Deal>;

    fn register_sale(&self, customer: Customer, car: Car) -> SaleRecord {
        let deal = self.create_deal();

        SaleRecord {
            client_type: deal.client_type(),
            final_price: deal.final_price(car.base_price),
            payment_terms: deal.payment_terms(car.base_price),
            insurance: deal.insurance(),
            service: deal.service(),
            customer,
            car,
        }
    }
}

pub struct CashDealCreator;

impl DealCreator for CashDealCreator {
    fn create_deal(&self) -> Box<dyn Deal> {
        Box::new(CashDeal)
    }
}

pub struct CreditDealCreator;

impl DealCreator for CreditDealCreator {
    fn create_deal(&self) -> Box<dyn Deal> {
        Box::new(CreditDeal)
    }
}

pub struct InstallmentDealCreator;

impl DealCreator for InstallmentDealCreator {
    fn create_deal(&self) -> Box<dyn Deal> {
        Box::new(InstallmentDeal)
    }
}

pub fn creator_for(text: &str) -> Option<Box<dyn DealCreator>> {
    match text {
        "1" => Some(Box::new(CashDealCreator)),
        "2" => Some(Box::new(CreditDealCreator)),
        "3" => Some(Box::new(InstallmentDealCreator)),
        _ => None,
    }
}
