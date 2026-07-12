# Month 1: Rust Foundation

## Goal

Build the foundation for MiniBricks as a Rust CLI project.

By the end of Month 1, I want to have:

- A Rust project created
- A basic CLI structure
- A working `minibricks init ./warehouse` command
- A warehouse folder layout
- An empty catalog file
- Basic error handling
- Basic tests
- A first design doc

---

## Current Project Context

MiniBricks is a local Rust-based mini lakehouse platform.

The long-term goal is to understand the internal layers behind platforms like Databricks:

- CLI / user interface
- Storage layout
- Catalog metadata
- SQL execution
- Transaction logs
- Workflow orchestration
- Data quality
- MERGE behavior
- REST API / control plane
- Distributed workers later

My learning flow is:
Content → Understanding → System Design → Applying → Review

---

## Catch-up Summary: Days 0–5

### What I have done so far

- Started the MiniBricks learning path.
- Focused on Rust basics before building the project.
- Read Rust Chapter 4: Understanding Ownership.
- Have not started real MiniBricks implementation yet.
- Current focus is understanding Rust ownership, borrowing, and data movement.

### Main concepts from Rust Chapter 4

Ownership means every value has one owner.
- When the owner goes out of scope, Rust automatically cleans up the value.
- Move means ownership transfers from one variable to another.
- Copy means simple values are duplicated automatically.
- Clone means manually creating another owned copy.
- Borrowing means using a value without taking ownership.

`&` means immutable borrow.
`&mut` means mutable borrow.

`String` owns text.
`&str` borrows text.

`PathBuf` owns a file path.
`&Path` borrows a file path.
std::path::{Path, PathBuf} is a path string object (essentially a wrapper around String)
For MiniBricks, the CLI command can own the path, but helper functions should borrow it.

Slices are borrowed views into part of data.

Think about what is being stored on the stack/heap and object types.

### Simple rules to remember

Own when storing.
Borrow when reading.
Mutably borrow when changing.
Clone only when I truly need another owned copy.