//! Runnable example from `docs/01-rust-impl-traits-and-oop-guide.md` (Section 9).
//!
//! Run from repo root:
//!   cargo run --example 01_event_sink

// 1. Closed set of domain events (enum + match)
enum DomainEvent {
    UserSignedUp { email: String },
    PaymentFailed { order_id: u64, reason: String },
}

impl DomainEvent {
    fn summary(&self) -> String {
        match self {
            DomainEvent::UserSignedUp { email } => format!("signup: {email}"),
            DomainEvent::PaymentFailed { order_id, reason } => {
                format!("payment_failed(order={order_id}): {reason}")
            }
        }
    }
}

// 2. Open extension point (trait)
trait EventSink {
    fn emit(&self, event: &DomainEvent);
}

// 3. Built-in sinks
struct ConsoleSink;

impl EventSink for ConsoleSink {
    fn emit(&self, event: &DomainEvent) {
        println!("[console] {}", event.summary());
    }
}

struct PrefixedAuditSink {
    service: String,
}

impl PrefixedAuditSink {
    fn new(service: &str) -> Self {
        Self {
            service: service.to_string(),
        }
    }
}

impl EventSink for PrefixedAuditSink {
    fn emit(&self, event: &DomainEvent) {
        println!("[audit:{}] {}", self.service, event.summary());
    }
}

// 4. Function accepting ANY sink via &dyn EventSink (zero heap allocation)
fn dispatch_one(sink: &dyn EventSink, event: &DomainEvent) {
    sink.emit(event);
}

// 5. Added later: a brand-new sink type — zero changes to dispatch_one or existing sinks
struct WebhookSink {
    endpoint: String,
}

impl WebhookSink {
    fn new(endpoint: &str) -> Self {
        Self {
            endpoint: endpoint.to_string(),
        }
    }
}

impl EventSink for WebhookSink {
    fn emit(&self, event: &DomainEvent) {
        println!("[webhook -> {}] {}", self.endpoint, event.summary());
    }
}

fn main() {
    let signup = DomainEvent::UserSignedUp {
        email: "ada@example.com".to_string(),
    };
    let failure = DomainEvent::PaymentFailed {
        order_id: 42,
        reason: "card_declined".to_string(),
    };

    // Part A: Borrowing with &dyn EventSink (stack-only, no Box)
    let console = ConsoleSink;
    let audit = PrefixedAuditSink::new("billing");
    dispatch_one(&console, &signup);
    dispatch_one(&audit, &signup);

    // Part B: Fan-out across a heterogeneous Vec<Box<dyn EventSink>>
    let sinks: Vec<Box<dyn EventSink>> = vec![
        Box::new(ConsoleSink),
        Box::new(PrefixedAuditSink::new("billing")),
        Box::new(WebhookSink::new("https://hooks.internal/alerts")),
    ];

    println!("\nFan-out payment failure:");
    for sink in &sinks {
        dispatch_one(sink.as_ref(), &failure);
    }
}
