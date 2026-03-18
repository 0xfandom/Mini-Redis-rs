mod store;
use store::{RedisStore, RedisValue};

fn main() {
    let mut redis = RedisStore::new();

    // String commands
    redis.set(String::from("name"), String::from("Arjun"));
    redis.set(String::from("city"), String::from("Indore"));

    println!("--- String Commands ---");
    match redis.get("name") {
        Some(RedisValue::Str(s)) => println!("GET name: {}", s),
        Some(RedisValue::Int(n)) => println!("GET name: {}", n),
        None                     => println!("(nil)"),
        _                        => println!("unknown type"),
    }

    // Integer commands
    println!("\n--- Integer Commands ---");
    redis.set_int(String::from("counter"), 0);
    println!("INCR counter: {:?}", redis.incr("counter"));
    println!("INCR counter: {:?}", redis.incr("counter"));
    println!("INCR counter: {:?}", redis.incr("counter"));

    // String operations
    println!("\n--- String Operations ---");
    redis.set(String::from("greeting"), String::from("Hello"));
    println!("APPEND: {:?}", redis.append("greeting", " World"));
    println!("STRLEN: {:?}", redis.strlen("greeting"));

    // List commands
    println!("\n--- List Commands ---");
    redis.rpush("fruits", String::from("apple")).unwrap();
    redis.rpush("fruits", String::from("banana")).unwrap();
    redis.rpush("fruits", String::from("cherry")).unwrap();
    println!("LRANGE: {:?}", redis.lrange("fruits", 0, 2));

    // Core commands
    println!("\n--- Core Commands ---");
    println!("EXISTS name: {}", redis.exists("name"));
    println!("KEYS: {:?}", redis.keys());
    println!("DEL name: {}", redis.del("name"));
    println!("EXISTS name: {}", redis.exists("name"));
    redis.flush();
    println!("KEYS after flush: {:?}", redis.keys());
}