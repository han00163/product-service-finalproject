use crate::model::Product;
use crate::configuration::Settings;

// Best Buy Canada electronics catalogue for the CST8915 final project.
// Prices in CAD from bestbuy.ca Top Deals (11 Dec 2026). Images are illustrations
// served from the public/ folder of store-front and store-admin.
pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Samsung 65\" 4K UHD Smart TV (2026)".to_string(),
            price: 649.99,
            description: "A 65-inch 4K HDR LED smart TV with Samsung's AI picture processing, built-in streaming apps and voice assistant support. Model UN65U7900HFXZC.".to_string(),
            image: "/tv.jpg".to_string()
        },
        Product {
            id: 2,
            name: "Lenovo IdeaPad Slim 3i 15.3\" Laptop".to_string(),
            price: 449.99,
            description: "A thin 15.3-inch Windows 11 laptop with an Intel Core 3 processor, 8 GB of RAM and a 128 GB SSD, in Luna Grey. Good for school, browsing and office work.".to_string(),
            image: "/laptop.jpg".to_string()
        },
        Product {
            id: 3,
            name: "Meta Quest 3S 128GB VR Headset".to_string(),
            price: 431.99,
            description: "An all-in-one virtual and mixed reality headset with 128 GB of storage and two touch controllers. No PC or console needed. Includes a 3-month Meta Horizon+ trial.".to_string(),
            image: "/vr-headset.jpg".to_string()
        },
        Product {
            id: 4,
            name: "Samsung Galaxy Tab A11+ 11\" 128GB".to_string(),
            price: 269.99,
            description: "An 11-inch Android tablet with 6 GB of RAM, 128 GB of storage and Wi-Fi, in Grey. Sized for streaming, reading and note-taking.".to_string(),
            image: "/tablet.jpg".to_string()
        },
        Product {
            id: 5,
            name: "Apple AirPods Pro 3".to_string(),
            price: 259.99,
            description: "True wireless earbuds with active noise cancellation and a MagSafe charging case. Transparency mode lets you hear your surroundings when you need to.".to_string(),
            image: "/earbuds-pro.jpg".to_string()
        },
        Product {
            id: 6,
            name: "Bambu Lab A1 mini 3D Printer".to_string(),
            price: 259.99,
            description: "A compact FDM 3D printer with automatic bed levelling, a built-in camera and print speeds up to 500 mm/s. Build volume 180 x 180 x 180 mm.".to_string(),
            image: "/3d-printer.jpg".to_string()
        },
        Product {
            id: 7,
            name: "Sony WH-CH720N Noise Cancelling Headphones".to_string(),
            price: 249.99,
            description: "Lightweight over-ear Bluetooth headphones with noise cancelling and long battery life, in Black.".to_string(),
            image: "/headphones.jpg".to_string()
        },
        Product {
            id: 8,
            name: "PlayStation 5 DualSense Wireless Controller".to_string(),
            price: 94.99,
            description: "The PS5 wireless controller with haptic feedback and adaptive triggers, in Midnight Black. Also works with PC, Mac and mobile devices.".to_string(),
            image: "/controller.jpg".to_string()
        },
        Product {
            id: 9,
            name: "JBL Go 4 Bluetooth Speaker".to_string(),
            price: 69.99,
            description: "A pocket-sized waterproof and dustproof Bluetooth speaker with punchy JBL Pro Sound, in Black.".to_string(),
            image: "/speaker.jpg".to_string()
        },
        Product {
            id: 10,
            name: "JBL Endurance Race 2 Sport Earbuds".to_string(),
            price: 39.99,
            description: "Noise cancelling true wireless sport earbuds with a secure fit for workouts, in Blue.".to_string(),
            image: "/earbuds-sport.jpg".to_string()
        }
    ]
}
