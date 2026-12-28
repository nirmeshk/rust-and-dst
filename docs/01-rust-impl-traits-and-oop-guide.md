# Rust impl, Traits, and OOP Guide

A comparative architectural guide bridging Java's object-oriented paradigms with Rust's capability-driven, memory-safe type system.

## 1. The `impl` Keyword in Rust

In Rust, the `impl` keyword (short for **implementation**) is used to define behavior for types—attaching methods to structs or enums, implementing traits, or specifying trait bounds in function signatures. It serves three primary functions across the language.

### Inherent Implementations (`impl Type`)

Attaches methods and associated functions directly to a concrete `struct` or `enum`.

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Associated function (no `self`) — often used as a constructor
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    // Method (takes `&self`) — called on an instance
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Mutable method (takes `&mut self`) — modifies the instance
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}
```

- **Capitalized `Self` vs. lowercase `self`:**
  - **`Self` (capital `S`)** is a built-in type alias for the type currently being implemented. Inside `impl Rectangle`, `Self` literally means `Rectangle`—writing `fn new(...) -> Rectangle { Rectangle { width, height } }` is 100% identical. Using `Self` avoids repeating long or generic type names and makes refactoring easier (Java doesn't have an exact keyword for this; you just repeat the class name).
  - **`self` (lowercase `s`)** refers to the current *instance* (like Java's `this`). In fact, `&self` and `&mut self` are shorthand for `self: &Self` and `self: &mut Self`.
- **Associated functions** do not take `self` and are invoked using path syntax `::` (e.g., `Rectangle::new(10, 20)`).
- **Methods** take `self`, `&self`, or `&mut self` as their first parameter and are invoked using dot syntax `.` (e.g., `rect.area()`).
- You can define multiple distinct `impl` blocks for the same type across a module.

### Trait Implementations (`impl Trait for Type`)

Defines how a specific type satisfies an explicit **trait** contract (Rust's equivalent to an interface).

```rust
trait Describable {
    fn describe(&self) -> String;
}

impl Describable for Rectangle {
    fn describe(&self) -> String {
        format!("{}x{} rectangle", self.width, self.height)
    }
}
```

### `impl Trait` in Function Signatures

Serves as an ergonomic shorthand for static dispatch and generics when callers or callees care about capability contracts rather than concrete representations.

- **As a parameter:**

```rust
fn print_info(item: &impl Describable) {
    println!("{}", item.describe());
}
```

- **As a return type:**

```rust
fn make_evens() -> impl Iterator<Item = i32> {
    (0..10).filter(|x| x % 2 == 0)
}
```

## 2. Associated Functions vs. Methods (The Java Equivalent)

A Rust **associated function** (lacking a `self` receiver) is the conceptual equivalent of a **`static` method** in Java. Because Rust does not reserve a `new` keyword or dedicated constructor grammar, `Rectangle::new(...)` serves the same role as Java static factories such as `LocalDate.of(...)` or `List.of(...)`.

- **No instance needed:**
  - **Rust:** Associated function (`fn new(...) -> Self`), called as `Rectangle::new(10, 20)`
  - **Java:** `static` method, called as `Rectangle.of(10, 20)`
- **Needs an instance:**
  - **Rust:** Method (`fn area(&self)`), called as `rect.area()`
  - **Java:** Instance method (with implicit `this`), called as `rect.area()`

### The Lambda & Method Reference Connection

Java exposes this precise distinction via method references:

- **Static method reference (no receiver):** `list.stream().map(Integer::parseInt)`
- **Unbound instance method reference (first argument supplies `this`):** `rects.stream().map(Rectangle::area)`

Because Rust makes `self` an explicit argument declaration, invoking `rect.area()` is syntax sugar for `Rectangle::area(&rect)`. Consequently, Rust methods can be supplied directly to higher-order functions and iterator adapters:

```rust
let areas: Vec<u32> = rects.iter().map(Rectangle::area).collect();
```

## 3. Instantiation & Memory: Stack vs. Heap

By default, Rust allocates all types on the **stack** unless indirection is explicitly configured.

### On the Stack (The Default)

Types are initialized inline using literal syntax or constructor-style helper functions:

```rust
let r1 = Rectangle { width: 10, height: 20 };
let r2 = Rectangle::new(10, 20);
```

When execution leaves the enclosing block, `r1` and `r2` are popped off the stack frame instantly without garbage collector intervention.

### On the Heap (Explicit)

To place memory on the heap, wrap the value explicitly within a smart pointer container like `Box::new(...)` (the direct counterpart to Java's reference allocation via `new`):

```rust
let r3 = Box::new(Rectangle::new(10, 20));
```

Dynamically sized collections (`String`, `Vec<T>`, `HashMap<K, V>`) hold constant-sized descriptors on the stack (pointer, capacity, and length) while pointing to payload buffers located on the heap.

### Java vs. Rust Memory Model

- **Stack allocation:**
  - **Java:** Only primitives (`int`, `boolean`, etc.) and object reference addresses live on the stack.
  - **Rust:** Default storage mode for *all* data types (`let r = Rectangle::new(10, 20);`).
- **Heap allocation:**
  - **Java:** All objects are heap-allocated (`new Rectangle(10, 20)`), and multiple variables can freely point to the same object.
  - **Rust:** Always opt-in via smart pointers or collections: `Box::new(...)` (single heap owner), `Rc` (Reference Counted — shared ownership on one thread), `Arc` (Atomic Reference Counted — thread-safe shared ownership), plus heap-backed collections like `Vec` and `String`.
- **Memory cleanup:**
  - **Java:** Tracing Garbage Collector reclaims unreachable objects asynchronously.
  - **Rust:** Deterministic cleanup via RAII (`Drop`) the instant a binding goes out of scope.

## 4. The "Soul" of `struct`, `impl`, and `trait`

Classical Java OOP designs systems around **taxonomies** (*"What is this entity?"*), binding together state variables, polymorphic dispatch, and inheritance hierarchies inside class declarations. Rust decouples these concerns into orthogonal mechanisms and abandons subclassing in favor of **capabilities** (*"What data is encapsulated, and what behaviors does it satisfy?"*):

1. **`struct` / `enum` (Pure Data):** Encapsulates memory layout, fields, and state.
2. **`impl` (Behavior):** Binds callable routines and transformations to data structures from the outside.
3. **`trait` (Capabilities):** Defines abstract behavioral contracts that can be attached retroactively to any type.

### Language Comparison: Java, C++, Go, and Rust

- **Data & Behavior:**
  - **Java & C++:** Fused together inside `class` (or C++ `struct`) declarations.
  - **Go:** Decoupled (`struct` + receiver functions).
  - **Rust:** Decoupled (`struct` / `enum` + separate `impl` blocks).
- **Inheritance:**
  - **Java:** Single implementation inheritance (`extends`).
  - **C++:** Multiple class inheritance.
  - **Go:** None (uses structural embedding instead).
  - **Rust:** None (uses composition and traits instead).
- **Interfaces / Contracts:**
  - **Java:** Explicit `interface` (`implements`).
  - **C++:** Abstract classes with pure virtual methods.
  - **Go:** Implicit `interface` (structural duck typing).
  - **Rust:** Explicit `trait` (`impl Trait for Type`).
- **Extending Built-in Types:**
  - **Java:** Not possible directly (requires wrapper classes or static utility methods).
  - **C++:** Not possible as member methods (uses free functions).
  - **Go:** Not possible directly (requires defining a new named type alias).
  - **Rust:** Supported—you can implement your own traits directly on built-in primitives like `i32`.

### Retroactive Implementation

Because `impl` declarations exist independently from the underlying struct definition, traits can be implemented on external or built-in standard types without mutating upstream codebases:

```rust
trait Greet {
    fn say_hi(&self);
}

impl Greet for i32 {
    fn say_hi(&self) {
        println!("Hello from the number {}!", self);
    }
}

fn main() {
    42.say_hi(); // Prints: Hello from the number 42!
}
```

## 5. How Complex Rust Programs Replace OOP

At enterprise scale, Rust replaces deep class hierarchies with four composable architectural design patterns:

### 1. Composition Over Inheritance ("Has-A", not "Is-A")

Nest component structs inside parent aggregates instead of extending base classes.

```rust
struct User {
    id: u64,
    email: String,
}

struct Admin {
    user: User,
    permissions: Vec<String>,
}
```

### 2. Closed Sets of Types (`enum` + `match`)

Use a **closed set** when you know *every* possible variant up front and external code should not be inventing new ones at runtime (e.g., payment methods your checkout supports, order states, AST nodes, or protocol messages).

- **Java equivalent:** A `sealed interface PaymentMethod permits CreditCard, PayPal, BankTransfer` paired with a pattern-matching `switch`.
- **Why Rust loves this:** Every variant lives inline on the stack (no heap allocation, no vtable), and the compiler enforces **exhaustiveness**—if you later add a new variant like `Crypto`, every `match` expression that forgets to handle it becomes a compile error.

```rust
enum PaymentMethod {
    CreditCard { last4: String, brand: String },
    PayPal { email: String },
    BankTransfer { iban: String },
}

fn process_payment(amount_cents: u64, method: &PaymentMethod) {
    match method {
        PaymentMethod::CreditCard { last4, brand } => {
            println!("Charging {}¢ to {} ending in {}", amount_cents, brand, last4);
        }
        PaymentMethod::PayPal { email } => {
            println!("Charging {}¢ via PayPal ({})", amount_cents, email);
        }
        PaymentMethod::BankTransfer { iban } => {
            println!("Initiating {}¢ transfer from {}", amount_cents, iban);
        }
    }
}
```

- **Trade-off:** Adding a new *operation* (a new function that `match`es on `PaymentMethod`) is effortless, while adding a new *variant* requires updating existing `match` blocks (with the compiler guiding you to every single one).

### 3. Open Sets of Types (`Box<dyn Trait>`)

Use an **open set** when the set of concrete types cannot be enumerated ahead of time—downstream crates, feature modules, or service teams should be able to plug in brand-new types without modifying your core code (classic Open-Closed Principle).

- **Java equivalent:** A standard (non-sealed) `interface RequestFilter { void check(Request req); }` (like Spring's `HandlerInterceptor` or Servlet `Filter`) held in a `List<RequestFilter>` where any module can register its own implementation.
- **Why Rust needs `Box<dyn Trait>` here:** A `Vec<T>` stores elements contiguously in memory, so every element must have the exact same byte size. Two structs implementing `RequestFilter`—say `MaxBodySize` (8 bytes) and `BearerAuth` (48 bytes)—cannot sit inline side-by-side in a `Vec`. Wrapping each in `Box<dyn RequestFilter>` puts the concrete struct on the heap and stores a uniform 16-byte fat pointer inside the `Vec`.

```rust
struct Request {
    path: String,
    auth_header: Option<String>,
    body_bytes: usize,
}

#[derive(Debug)]
struct Rejection {
    status: u16,
    reason: String,
}

trait RequestFilter {
    fn name(&self) -> &str;
    fn check(&self, req: &Request) -> Result<(), Rejection>;
}

// 8 bytes (one usize)
struct MaxBodySize {
    limit_bytes: usize,
}

impl RequestFilter for MaxBodySize {
    fn name(&self) -> &str { "max_body_size" }

    fn check(&self, req: &Request) -> Result<(), Rejection> {
        if req.body_bytes > self.limit_bytes {
            return Err(Rejection {
                status: 413,
                reason: format!("body {} exceeds limit {}", req.body_bytes, self.limit_bytes),
            });
        }
        Ok(())
    }
}

// 48 bytes (two Strings)
struct BearerAuth {
    required_prefix: String,
    issuer: String,
}

impl RequestFilter for BearerAuth {
    fn name(&self) -> &str { "bearer_auth" }

    fn check(&self, req: &Request) -> Result<(), Rejection> {
        match &req.auth_header {
            Some(h) if h.starts_with(&self.required_prefix) => Ok(()),
            _ => Err(Rejection {
                status: 401,
                reason: format!("missing valid token for issuer {}", self.issuer),
            }),
        }
    }
}

// Core framework code — never needs to change when new filters are added
struct RequestPipeline {
    filters: Vec<Box<dyn RequestFilter>>,
}

impl RequestPipeline {
    fn new() -> Self {
        Self { filters: Vec::new() }
    }

    // Idiomatic registration: accept any concrete filter `F` and box it internally
    // so callers don't repeat `Box::new(...)` everywhere.
    // `+ 'static` means `F` owns its data (no short-lived borrowed references).
    fn add<F: RequestFilter + 'static>(&mut self, filter: F) {
        self.filters.push(Box::new(filter));
    }

    fn execute(&self, req: &Request) -> Result<(), Rejection> {
        for filter in &self.filters {
            // Auto-deref unwraps `&Box<dyn RequestFilter>` -> `&dyn RequestFilter`,
            // then dispatches `check()` through that filter's vtable.
            if let Err(err) = filter.check(req) {
                println!("Blocked by [{}]: {} ({})", filter.name(), err.reason, err.status);
                return Err(err);
            }
        }
        Ok(())
    }
}

// Later, in a separate service crate: add a domain-specific filter without touching RequestPipeline
struct MaintenanceWindow {
    blocked_prefix: String,
}

impl RequestFilter for MaintenanceWindow {
    fn name(&self) -> &str { "maintenance_window" }

    fn check(&self, req: &Request) -> Result<(), Rejection> {
        if req.path.starts_with(&self.blocked_prefix) {
            return Err(Rejection {
                status: 503,
                reason: format!("{} is temporarily under maintenance", self.blocked_prefix),
            });
        }
        Ok(())
    }
}

// Assembling and running the pipeline from runtime config
fn build_pipeline(require_auth: bool, maintenance_mode: bool) -> RequestPipeline {
    let mut pipeline = RequestPipeline::new();

    pipeline.add(MaxBodySize { limit_bytes: 1_048_576 });

    // Runtime-conditional registration: the exact set of filter types isn't fixed at compile time
    if require_auth {
        pipeline.add(BearerAuth {
            required_prefix: "Bearer ".to_string(),
            issuer: "auth.internal".to_string(),
        });
    }

    if maintenance_mode {
        pipeline.add(MaintenanceWindow {
            blocked_prefix: "/v1/billing".to_string(),
        });
    }

    pipeline
}

fn handle_request(pipeline: &RequestPipeline, req: &Request) {
    match pipeline.execute(req) {
        Ok(()) => println!("200 OK — forwarded {}", req.path),
        Err(rej) => println!("{} — {}", rej.status, rej.reason),
    }
}
```

#### Drilling into `Vec<Box<dyn RequestFilter>>`

- **Read the type from the inside out:**
  - `dyn RequestFilter` — an unsized trait object ("some concrete type that implements `RequestFilter`", whose size is unknown at compile time).
  - `Box<dyn RequestFilter>` — moves that concrete value onto the heap and stores a fixed-size **fat pointer** (on 64-bit: 8-byte pointer to the struct's fields + 8-byte pointer to its vtable).
  - `Vec<Box<dyn RequestFilter>>` — a contiguous growable array of those uniform 16-byte fat pointers.
- **Hide `Box::new(...)` behind a generic helper:** Exposing `fn add<F: RequestFilter + 'static>(&mut self, filter: F)` is standard Rust API design. Callers pass plain structs (`pipeline.add(MaxBodySize { ... })`) while the pipeline handles heap-boxing internally. The `+ 'static` bound does *not* mean "global variable"—it simply requires that the filter owns its data (like `String`) instead of borrowing a temporary stack reference that could dangle after `add()` returns.
- **Why generics alone won't work here:** In `build_pipeline`, whether `BearerAuth` or `MaintenanceWindow` gets pushed depends on runtime configuration flags. A single statically typed generic `Vec<F>` can only hold *one* concrete filter type, whereas `Vec<Box<dyn RequestFilter>>` lets you mix any combination at runtime.
- **How iteration dispatches calls:** Inside `for filter in &self.filters`, each `filter` has type `&Box<dyn RequestFilter>`. Calling `filter.check(req)` automatically dereferences through `Box` to `&dyn RequestFilter` and invokes the concrete `check` function via that element's vtable.
- **Scaling to multi-threaded / async servers:** `Box<dyn RequestFilter>` is single-owner and not guaranteed thread-safe. In a real web server (e.g., Axum/Tokio) sharing one pipeline across worker threads, swap it to `Vec<Arc<dyn RequestFilter + Send + Sync>>`—the exact same pattern, just reference-counted and thread-safe.
- **Trade-off:** Adding a new *type* (`MaintenanceWindow`) requires zero changes to `RequestPipeline` or existing filters, while adding a new required *method* to `RequestFilter` means updating every implementor.
- **Rule of thumb:** Default to `enum` + `match` when you own the full list of variants; reach for `dyn Trait` when you want an open extension point for callers, config-driven pipelines, or plugins.

### 4. System Architecture Patterns

#### Dependency Injection via Traits

In Java (Spring/Guice), you inject an `interface` into a service constructor so production uses a real database and tests inject a fake or mock. Rust does the exact same thing with a trait—and gives you two wiring styles:

```rust
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct User {
    id: u64,
    email: String,
}

trait UserRepository {
    fn find_by_id(&self, id: u64) -> Option<User>;
}

// Production implementation
struct PostgresUserRepo {
    connection_url: String,
}

impl UserRepository for PostgresUserRepo {
    fn find_by_id(&self, id: u64) -> Option<User> {
        println!("Querying {} for user {}", self.connection_url, id);
        Some(User { id, email: "ada@example.com".to_string() })
    }
}

// Test implementation — plain struct, no mocking framework needed
struct InMemoryUserRepo {
    users: HashMap<u64, User>,
}

impl UserRepository for InMemoryUserRepo {
    fn find_by_id(&self, id: u64) -> Option<User> {
        self.users.get(&id).cloned()
    }
}
```

- **Style A — Static DI with Generics (`<R: UserRepository>`):**

```rust
// Generic struct with a trait bound — Rust's equivalent of Java's
// `class UserService<R extends UserRepository>`.
// (`R` is just a conventional name for "Repository"; `T` or `Repo` works identically.)
// Unlike `dyn`, there is no pointer or vtable: `R` is a concrete type chosen at
// compile time and stored directly inline inside `UserService`.
struct UserService<R: UserRepository> {
    repo: R, // Owned by value (no Box/Arc needed because R's exact size is known!)
}

// Why is `<R>` written TWICE here?
// 1. `impl<R: UserRepository>` declares the generic parameter `R` for this impl block
//    (needed because Rust `impl` blocks live outside the `struct` definition).
// 2. `UserService<R>` says we're implementing methods for the generic struct using that `R`.
impl<R: UserRepository> UserService<R> {
    // `Self` here means `UserService<R>`
    fn new(repo: R) -> Self {
        Self { repo }
    }

    fn get_email(&self, id: u64) -> Option<String> {
        // Direct static call to R's `find_by_id` (no vtable); `.map(|u| u.email)`
        // is a closure just like Java's `Optional.map(u -> u.email)`.
        self.repo.find_by_id(id).map(|u| u.email)
    }
}

// At compile time, Rust stamps out TWO distinct concrete types (monomorphization):
// - UserService<PostgresUserRepo> (in prod)
// - UserService<InMemoryUserRepo> (in tests)
// Prod: let svc = UserService::new(PostgresUserRepo { connection_url: "postgres://...".into() });
// Test: let svc = UserService::new(InMemoryUserRepo { users: HashMap::new() });
```

  - **How this differs from `dyn` (`Box<dyn ...>` / `Arc<dyn ...>`):** `<R: UserRepository>` is **compile-time generics** (static dispatch—each concrete `R` produces its own specialized `UserService<R>` with `repo` stored inline by value). `Arc<dyn UserRepository>` in Style B below is **runtime polymorphism** (dynamic dispatch—one single `DynamicUserService` type that holds a heap pointer + vtable to *any* repo at runtime).
  - **Pros:** Zero runtime overhead (monomorphized and inlined by the compiler).
  - **Cons:** The generic parameter `<R>` leaks into every outer struct, router, or handler that holds `UserService<R>`.

- **Style B — Dynamic DI with `Arc<dyn UserRepository + Send + Sync>`:**

```rust
struct DynamicUserService {
    // `Arc` = Atomic Reference Counted pointer (thread-safe shared heap ownership).
    // Unlike `Box` (single owner), `Arc` lets multiple services/threads hold pointers
    // to the same repository; it frees the repo automatically when the last handle drops.
    // `+ Send + Sync` guarantees the underlying repo is safe to share across threads.
    repo: Arc<dyn UserRepository + Send + Sync>,
}

impl DynamicUserService {
    fn new(repo: Arc<dyn UserRepository + Send + Sync>) -> Self {
        Self { repo }
    }

    fn get_email(&self, id: u64) -> Option<String> {
        self.repo.find_by_id(id).map(|u| u.email)
    }
}

// Closest feel to Java constructor injection — and safe to share across worker threads:
// let repo: Arc<dyn UserRepository + Send + Sync> = Arc::new(InMemoryUserRepo { users: HashMap::new() });
// `Arc::clone(&repo)` only increments the atomic ref-count (does NOT copy the repo data):
// let svc = DynamicUserService::new(Arc::clone(&repo));
```

  - **What is `Arc` (and how does it differ from C++ `std::shared_ptr`)?** In Java, you can pass the same `UserRepository` reference to multiple services and threads, and the GC cleans it up when nobody holds it. Because Rust has no GC and `Box<T>` only allows a *single* owner, `Arc<T>` (**Atomic Reference Counted**) puts `T` on the heap with a thread-safe reference counter—`Arc::clone` cheaply bumps the counter, and the object is dropped deterministically when the count reaches zero. (For single-threaded shared ownership without atomic overhead, Rust also has `Rc<T>`.) Unlike C++'s `std::shared_ptr<T>`—which only makes the *ref-count* atomic and still lets multiple threads mutate `T` unsafely—`Arc<T>` only hands out immutable `&T` references by default (like `std::shared_ptr<const T>`) and requires `T: Send + Sync` to cross thread boundaries. If you need shared *mutation* across threads, the compiler forces you to wrap the data in a lock: `Arc<Mutex<T>>` or `Arc<RwLock<T>>`.
  - **Decoding `T: Send + Sync` and `dyn UserRepository + Send + Sync`:**
    - **The syntax (`:` and `+`):** `:` means *"must implement"* and `+` means *"and"*—just like Java's `<T extends A & B>`. So `T: Send + Sync` means *"type `T` implements both `Send` and `Sync`"*, and `dyn UserRepository + Send + Sync` means *"any concrete type implementing `UserRepository`, `Send`, and `Sync`."*
    - **What `Send` and `Sync` mean:** Both are **marker traits** (zero methods—pure compile-time badges, like Java's `Serializable`, except compiler-enforced):
      - **`Send`:** Safe to *move ownership* of a value from one thread to another.
      - **`Sync`:** Safe for multiple threads to read a value concurrently via shared `&T` references (formally, `T` is `Sync` if `&T` is `Send`).
    - **Auto traits (you don't implement them manually):** The compiler automatically marks your struct `Send` and `Sync` whenever all of its fields are `Send` and `Sync` (e.g., `String`, `u64`, `HashMap`, `Mutex<T>`). If a struct contains something thread-unsafe like `Rc<T>` (non-atomic ref-count), the compiler automatically *withholds* `Send`/`Sync` and rejects sending it across threads at compile time.
    - **Why you have to write `+ Send + Sync` on `dyn`:** With a concrete struct, the compiler sees every field and auto-checks thread safety. With `dyn UserRepository`, the concrete struct is erased—so unless you explicitly add `+ Send + Sync`, the compiler has to assume the hidden type *might* be thread-unsafe and won't let you share `Arc<dyn UserRepository>` across threads.
  - **Pros:** Concrete type (`DynamicUserService`, no generics spreading across the codebase), shareable across async threads via `Arc::clone`, and swappable at runtime from config.
  - **Cons:** One vtable call per method—completely negligible next to a database or network round-trip.

#### Other Structural Patterns

- **Modules & Crates for Encapsulation:** Visibility is controlled at module boundaries; definitions remain private by default unless decorated with `pub`.
- **Flat Data over Complex Object Graphs:** Avoid mutual pointer cycles by storing state in central normalized collections (e.g., `HashMap<OrderId, Order>`) navigated via discrete entity IDs.

### Java OOP to Idiomatic Rust Cheat Sheet

- `class Child extends Parent` -> Composition (`struct Child { parent: Parent }`)
- Sealed class / fixed hierarchy -> `enum` + `match` pattern deconstruction
- `List<MyInterface>` -> `Vec<Box<dyn MyTrait>>`
- Dependency Injection / Mocking -> Generic trait bounds (`<R: UserRepository>`) or `Arc<dyn UserRepository + Send + Sync>`
- Packages & JAR distributions -> Modules (`mod`) & Crates (`Cargo.toml`)
- Circular object graphs -> Flat associative maps + generational handles or IDs

## 6. Modeling State Safely: Illegal States, `Option`, and `Result`

Building on the closed-set `enum` pattern from Section 5, Rust's `enum`s go well beyond replacing inheritance—they are how Rust eliminates entire classes of runtime bugs (`NullPointerException`, inconsistent object states, and unchecked exceptions).

### Make Illegal States Unrepresentable

In Java, a single `Order` class often accumulates nullable fields (`trackingNumber`, `cancelReason`, `refunded`) that only make sense in certain statuses—forcing defensive `null` checks everywhere. In Rust, each variant carries *only* the fields valid for that state, and you can attach methods directly to the `enum` with `impl`:

```rust
enum OrderStatus {
    Pending,
    Shipped { tracking_number: String },
    Cancelled { reason: String, refunded: bool },
}

impl OrderStatus {
    fn summary(&self) -> String {
        match self {
            OrderStatus::Pending => "Waiting to ship".to_string(),
            OrderStatus::Shipped { tracking_number } => {
                format!("On the way! Tracking: {}", tracking_number)
            }
            OrderStatus::Cancelled { reason, .. } => {
                format!("Cancelled: {}", reason)
            }
        }
    }
}
```

It is now a compile error to construct a `Pending` order with a tracking number or access `tracking_number` on a `Cancelled` order.

### `Option<T>` and `Result<T, E>` Are Just Enums

Rust has no `null` and no thrown exceptions. Instead, both are plain standard-library enums checked by the exact same exhaustiveness rules:

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- **`Option<T>`** replaces nullable references (like Java's `Optional<T>`, except enforced everywhere by the type system with zero wrapper allocation overhead).
- **`Result<T, E>`** replaces checked/unchecked exceptions, making failure paths explicit values you handle with `match` or propagate cleanly with `?`.

## 7. Dispatch Trade-offs & Dyn Compatibility

Sections 5.3 and 5.4 showed `Box<dyn Trait>` and `Arc<dyn Trait + Send + Sync>` in action. This section zooms out on *how* to pick between static and dynamic dispatch, which pointer wrapper to use, and which traits are allowed behind `dyn`.

### Choosing the Right Trait-Object Pointer

- **`&dyn Trait`** — borrowed, zero heap allocation. Best for function parameters that just need to inspect or invoke a trait without taking ownership.
- **`Box<dyn Trait>`** — single-owner heap allocation. Best for storing heterogeneous types inside a struct or `Vec` owned by one component (like `RequestPipeline`).
- **`Arc<dyn Trait + Send + Sync>`** — shared, thread-safe heap allocation. Best for services and repositories shared across threads or async handlers (like `DynamicUserService`).
- **Scope rule:** `dyn` always modifies a **trait**, never a concrete **struct**.

### Static vs. Dynamic Dispatch

- **Static Dispatch (Generics / `impl Trait`):**
  - **Mechanism:** Monomorphization generates dedicated, specialized machine code for each concrete type at compile time.
  - **Performance:** Peak performance; eligible for aggressive compiler inlining (zero runtime dispatch cost), at the trade-off of slightly larger compiled binaries.
  - **Collections:** Homogeneous collections only (`Vec<MaxBodySize>`).
  - **Best for:** Hot loops, computational pipelines, numeric routines, and standard collections.

- **Dynamic Dispatch (`&dyn Trait` / `Box<dyn Trait>` / `Arc<dyn Trait>`):**
  - **Mechanism:** Runtime lookup through a virtual method table (`vtable`).
  - **Performance:** One pointer-indirection per call; generally prevents inlining across the dynamic boundary.
  - **Collections:** Supports heterogeneous collections (`Vec<Box<dyn RequestFilter>>`).
  - **Best for:** HTTP middleware chains, DI boundaries around I/O, plugin architectures, and heterogeneous stores.

### Dyn Compatibility (Object Safety)

Not every trait can be turned into a `dyn Trait`. Because a vtable is a fixed table of function pointers generated once per concrete type, a trait is **not dyn-compatible** if:

- A method returns `Self` by value (e.g., `Clone::clone(&self) -> Self`), because the caller wouldn't know how many bytes to allocate on the stack for the return value.
- A method introduces its own generic type parameter (e.g., `fn parse<T>(&self, input: &str) -> T`), because there would be infinitely many possible `T`s—impossible to fit into a finite vtable.

## 8. Implementing & Requiring Multiple Traits

Structs can fulfill an arbitrary number of traits through standalone implementation declarations:

```rust
trait Speak {
    fn speak(&self);
}

trait Swim {
    fn swim(&self);
}

struct Duck {
    name: String,
}

impl Speak for Duck {
    fn speak(&self) {
        println!("{} says Quack!", self.name);
    }
}

impl Swim for Duck {
    fn swim(&self) {
        println!("{} is paddling!", self.name);
    }
}
```

### Requiring Multiple Traits (`+` Syntax)

- **Inline Parameter Bounds:** `fn put_in_pond(creature: &(impl Speak + Swim))`
- **Generic Parameter Bounds:** `fn put_in_pond<T: Speak + Swim>(creature: &T)`
- **`where` Clause Formatting:**

```rust
fn put_in_pond<T>(creature: &T)
where
    T: Speak + Swim,
{
    creature.speak();
    creature.swim();
}
```

### Combining Traits with `dyn` (Supertraits)

Because Rust only allows a single non-auto trait in a trait object (even `&dyn (Speak + Swim)` will not compile—only auto traits like `Send` and `Sync` can be added with `+`), combine multiple behaviors using a composite **supertrait**:

```rust
trait Waterfowl: Speak + Swim {}
impl Waterfowl for Duck {}

fn put_in_pond_dyn(creature: &dyn Waterfowl) {
    creature.speak();
    creature.swim();
}
```

## 9. Complete Runnable Example

The following end-to-end program ties together the core pieces from this guide—an `enum` event payload, inherent `impl` constructors, trait implementations, zero-heap borrowing via `&dyn EventSink`, and heterogeneous heap ownership via `Vec<Box<dyn EventSink>>`:

```rust
// 1. Closed set of domain events (enum + match)
enum DomainEvent {
    UserSignedUp { email: String },
    PaymentFailed { order_id: u64, reason: String },
}

impl DomainEvent {
    fn summary(&self) -> String {
        match self {
            DomainEvent::UserSignedUp { email } => format!("signup: {}", email),
            DomainEvent::PaymentFailed { order_id, reason } => {
                format!("payment_failed(order={}): {}", order_id, reason)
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
        Self { service: service.to_string() }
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
        Self { endpoint: endpoint.to_string() }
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

    // --- Part A: Borrowing with &dyn EventSink (stack-only, no Box) ---
    let console = ConsoleSink;
    let audit = PrefixedAuditSink::new("billing");
    dispatch_one(&console, &signup);
    dispatch_one(&audit, &signup);

    // --- Part B: Fan-out across a heterogeneous Vec<Box<dyn EventSink>> ---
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
```

### Expected Output

```text
[console] signup: ada@example.com
[audit:billing] signup: ada@example.com

Fan-out payment failure:
[console] payment_failed(order=42): card_declined
[audit:billing] payment_failed(order=42): card_declined
[webhook -> https://hooks.internal/alerts] payment_failed(order=42): card_declined
```

### Key Takeaways from `main()`

- **Closed + Open Working Together:** `DomainEvent` is a closed `enum` (exhaustive `match`), while `EventSink` is an open `trait` (new sinks like `WebhookSink` plug in without changing callers).
- **Zero-Heap Borrowing (`&dyn EventSink`):** Passing `&console` or `&audit` into `dispatch_one` constructs a stack-only fat pointer—no heap allocation needed.
- **Unwrapping `Box` with `.as_ref()`:** Converts `&Box<dyn EventSink>` from iterating `&sinks` into `&dyn EventSink` so it can be passed directly to `dispatch_one`.
