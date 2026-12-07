```mermaid
classDiagram
    direction LR

    class Order {
        <<trait>>
        +add_snowboards(item: SkiMuneris, quantity: u32)
        +total_price() f64
        +print_receipt()
    }
    class StandardOrder {
        -service: Box~dyn RentalService~
        -lines: Vec~OrderLine~
        +new(service) StandardOrder
    }
    class GroupOrder {
        -service: Box~dyn RentalService~
        -lines: Vec~OrderLine~
        +new(service) GroupOrder
        -has_discount() bool
    }
    class RentalService {
        <<trait>>
        +name() str
        +unit_price(item: SkiMuneris) f64
        +adjustment_price(item: SkiMuneris) f64
    }
    class CityRental
    class ResortRental
    class OrderLine {
        -item: SkiMuneris
        -quantity: u32
    }
    class SkiMuneris {
        +id: u32
        +brand: Brand
        +shoe_size: u8
        +direction: Direction
        +new(id, brand, shoe_size, direction) SkiMuneris
    }
    class Brand {
        <<enumeration>>
        Burton
        Salomon
        Nitro
        +name() str
    }
    class Direction {
        <<enumeration>>
        Right
        Left
        +name() str
    }

    Order <|.. StandardOrder
    Order <|.. GroupOrder
    RentalService <|.. CityRental
    RentalService <|.. ResortRental
    StandardOrder *-- RentalService : міст
    GroupOrder *-- RentalService : міст
    StandardOrder *-- "0..*" OrderLine
    GroupOrder *-- "0..*" OrderLine
    OrderLine *-- SkiMuneris
    SkiMuneris *-- Brand
    SkiMuneris *-- Direction
```
