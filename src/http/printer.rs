use crate::http::models::Response;

pub struct ResponsePrinter;

impl ResponsePrinter {
    pub fn print(response: Response) {
        println!("────────────────────────────────────────────");

        println!("Status: {}", response.status);

        println!("Time: {} ms", response.duration.as_millis());

        println!("Size: {}", Self::format_size(response.size));

        println!("────────────────────────────────────────────");

        match serde_json::from_str::<serde_json::Value>(&response.body) {
            Ok(json) => {
                println!("{}", serde_json::to_string_pretty(&json).unwrap());
            }
            Err(_) => {
                println!("{}", response.body);
            }
        }
    }

    fn format_size(size: usize) -> String {
        if size < 1024 {
            format!("{} B", size)
        } else {
            format!("{:.1} KB", size as f64 / 1024.0)
        }
    }
}
