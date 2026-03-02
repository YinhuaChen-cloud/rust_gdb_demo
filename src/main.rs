use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct User {
    id: u32,
    name: String,
    tags: Vec<String>,
}

#[derive(Debug)]
enum Event {
    Start,
    Tick(u32),
    Stop,
}

fn print_banner() {
    println!("========================================================");
    println!("Rust GDB Demo Start");
    println!("This program prints many strings for rust-gdb practice");
    println!("========================================================");
}

fn print_static_messages() {
    println!("msg-01: hello from rust");
    println!("msg-02: this is a debugging sample");
    println!("msg-03: many println statements are intentional");
    println!("msg-04: checking variable values");
    println!("msg-05: checking call stack");
    println!("msg-06: checking thread behavior");
    println!("msg-07: checking vector and string layouts");
    println!("msg-08: checking enum values");
    println!("msg-09: breakpoints are useful");
    println!("msg-10: watch expressions can be added");
    println!("msg-11: step over and step into");
    println!("msg-12: next and finish commands");
    println!("msg-13: inspect user struct");
    println!("msg-14: inspect event enum");
    println!("msg-15: inspect local variables");
    println!("msg-16: inspect loop index");
    println!("msg-17: print stack backtrace");
    println!("msg-18: evaluate simple arithmetic");
    println!("msg-19: compare before and after mutation");
    println!("msg-20: demo message end");
}

fn generate_users() -> Vec<User> {
    let mut users = Vec::new();
    for i in 1..=5 {
        let user = User {
            id: i,
            name: format!("user-{i}"),
            tags: vec![format!("tag-{i}-A"), format!("tag-{i}-B")],
        };
        println!("generate_users: created {:?}", user);
        users.push(user);
    }
    users
}

fn print_events() {
    let events = vec![Event::Start, Event::Tick(1), Event::Tick(2), Event::Tick(3), Event::Stop];
    for event in events {
        match event {
            Event::Start => println!("event: start"),
            Event::Tick(v) => println!("event: tick -> {}", v),
            Event::Stop => println!("event: stop"),
        }
    }
}

fn run_counter(name: &str, n: u32) {
    println!("counter({}) begin", name);
    for i in 0..n {
        println!("counter({}) i = {}", name, i);
        thread::sleep(Duration::from_millis(80));
    }
    println!("counter({}) end", name);
}

fn main() {
    print_banner();
    print_static_messages();

    let mut users = generate_users();
    println!("main: users len = {}", users.len());

    if let Some(first) = users.get_mut(0) {
        println!("before mutation: {:?}", first);
        first.name.push_str("-updated");
        first.tags.push("tag-extra".to_string());
        println!("after mutation: {:?}", first);
    }

    print_events();

    for i in 1..=15 {
        println!("loop-print-{:02}: This is a long list of output lines", i);
    }

    let t1 = thread::spawn(|| run_counter("A", 5));
    let t2 = thread::spawn(|| run_counter("B", 4));

    t1.join().expect("thread A panicked");
    t2.join().expect("thread B panicked");

    println!("Rust GDB Demo Finished");
}
