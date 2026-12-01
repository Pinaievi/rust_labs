pub trait Deal {
    fn client_type(&self) -> &'static str;
    fn final_price(&self, base_price: u64) -> u64;
    fn payment_terms(&self, base_price: u64) -> String;
    fn insurance(&self) -> &'static str;
    fn service(&self) -> &'static str;
}

pub struct CashDeal;

impl Deal for CashDeal {
    fn client_type(&self) -> &'static str {
        "Повна оплата"
    }

    fn final_price(&self, base_price: u64) -> u64 {
        base_price * 90 / 100
    }

    fn payment_terms(&self, base_price: u64) -> String {
        format!("одним платежем {}$", self.final_price(base_price))
    }

    fn insurance(&self) -> &'static str {
        "ОСЦПВ (обов'язкове страхування), КАСКО за бажанням"
    }

    fn service(&self) -> &'static str {
        "гарантія 5 років, перші 2 ТО безкоштовно"
    }
}

pub struct CreditDeal;

impl CreditDeal {
    const MONTHS: u64 = 36;

    fn down_payment(base_price: u64) -> u64 {
        base_price * 20 / 100
    }

    fn loan_with_interest(base_price: u64) -> u64 {
        let loan = base_price - Self::down_payment(base_price);
        loan * 130 / 100
    }
}

impl Deal for CreditDeal {
    fn client_type(&self) -> &'static str {
        "Кредит"
    }

    fn final_price(&self, base_price: u64) -> u64 {
        Self::down_payment(base_price) + Self::loan_with_interest(base_price)
    }

    fn payment_terms(&self, base_price: u64) -> String {
        let debt = Self::loan_with_interest(base_price);
        let monthly = debt / Self::MONTHS;
        let last = debt - monthly * (Self::MONTHS - 1);

        format!(
            "перший внесок {}$, далі {} платежів по {}$ та останній {}$",
            Self::down_payment(base_price),
            Self::MONTHS - 1,
            monthly,
            last
        )
    }

    fn insurance(&self) -> &'static str {
        "ОСЦПВ + повне КАСКО (вимога банку) + страхування життя позичальника"
    }

    fn service(&self) -> &'static str {
        "гарантія 3 роки, обслуговування лише в офіційному сервісі"
    }
}

pub struct InstallmentDeal;

impl InstallmentDeal {
    const MONTHS: u64 = 12;
}

impl Deal for InstallmentDeal {
    fn client_type(&self) -> &'static str {
        "Розтермінування"
    }

    fn final_price(&self, base_price: u64) -> u64 {
        base_price * 97 / 100
    }

    fn payment_terms(&self, base_price: u64) -> String {
        let total = self.final_price(base_price);
        let monthly = total / Self::MONTHS;
        let last = total - monthly * (Self::MONTHS - 1);

        format!(
            "{} платежів по {}$ та останній {}$, без відсотків",
            Self::MONTHS - 1,
            monthly,
            last
        )
    }

    fn insurance(&self) -> &'static str {
        "ОСЦПВ + часткове КАСКО (викрадення та повна загибель)"
    }

    fn service(&self) -> &'static str {
        "гарантія 4 роки, перше ТО безкоштовно"
    }
}
