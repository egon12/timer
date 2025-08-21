use std::env;
use std::thread;
use std::time::Duration;
use notify_rust::Notification;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("Usage: {} <number> <unit>", args[0]);
        println!("Example: {} 10 minutes", args[0]);
        println!("Supported units: seconds, minutes, hours");
        return;
    }
    
    let duration_value: u64 = match args[1].parse() {
        Ok(val) => val,
        Err(_) => {
            println!("Error: '{}' is not a valid number", args[1]);
            return;
        }
    };
    
    let unit = &args[2].to_lowercase();
    
    let duration_seconds = match unit.as_str() {
        "second" | "seconds" | "s" => duration_value,
        "minute" | "minutes" | "m" => duration_value * 60,
        "hour" | "hours" | "h" => duration_value * 3600,
        _ => {
            println!("Error: '{}' is not a supported unit", args[2]);
            println!("Supported units: seconds, minutes, hours");
            return;
        }
    };
    
    let unit_display = match unit.as_str() {
        "second" | "seconds" | "s" => if duration_value == 1 { "second" } else { "seconds" },
        "minute" | "minutes" | "m" => if duration_value == 1 { "minute" } else { "minutes" },
        "hour" | "hours" | "h" => if duration_value == 1 { "hour" } else { "hours" },
        _ => unit,
    };
    
    println!("Timer started for {} {}", duration_value, unit_display);
    
    // Countdown timer
    for remaining in (1..=duration_seconds).rev() {
        if remaining <= 10 || remaining % 60 == 0 {
            let mins = remaining / 60;
            let secs = remaining % 60;
            if mins > 0 {
                println!("{}:{:02} remaining", mins, secs);
            } else {
                println!("{} seconds remaining", secs);
            }
        }
        thread::sleep(Duration::from_secs(1));
    }
    
    println!("🎉 {} {} done!", duration_value, unit_display);
    
    // Send macOS notification
    let notification_result = Notification::new()
        .summary("Timer Complete!")
        .body(&format!("🎉 {} {} done!", duration_value, unit_display))
        .icon("clock")
        .timeout(5000) // 5 seconds
        .show();
    
    if let Err(e) = notification_result {
        eprintln!("Failed to send notification: {}", e);
    }
}
