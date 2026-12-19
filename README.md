# Rust vs C++ — Memory Management, Performance, and Hardware Control

**A practical systems programming tutorial by Gate & Kernel.**

This repository contains nine code examples accompanying our Rust vs C++ tutorial. It explores how two systems programming languages approach memory management, resource ownership, memory safety, software design, and low-level hardware access.

Each example is organized by chapter to help you follow the tutorial and experiment with the concepts independently.

## What You Will Learn

- How Rust and C++ manage memory and system resources
- How ownership, borrowing, and lifetimes work in Rust
- Why use-after-free errors can occur in C++
- How Rust detects certain memory safety violations at compile time
- How C++ classes compare with Rust structs and implementation blocks
- How both languages access hardware registers through Memory-Mapped I/O (MMIO)

## Source Code Examples

| Chapter | File | Description |
|---------|------|-------------|
| 05 | [05-owner.rs](05-owner.rs) | Ownership transfer in Rust |
| 05 | [05-moved-error.rs](05-moved-error.rs) | Accessing a moved value |
| 06 | [06-borrow.rs](06-borrow.rs) | Borrowing and shared references |
| 07 | [07-use-after-free.cpp.txt](07-use-after-free.cpp.txt) | C++ use-after-free example |
| 07 | [07-drop-error.rs](07-drop-error.rs) | Accessing a value after drop |
| 08 | [08-sensor.cpp](08-sensor.cpp) | C++ class and member function |
| 08 | [08-sensor.rs](08-sensor.rs) | Rust struct and implementation block |
| 11 | [11-mmio.cpp.txt](11-mmio.cpp.txt) | C++ volatile hardware register access |
| 11 | [11-mmio.rs.txt](11-mmio.rs.txt) | Rust volatile hardware register access |

## Getting Started

### Requirements

- Linux or Windows Subsystem for Linux (WSL)
- Rust compiler (rustc)
- C++ compiler (g++)
- Git, if cloning the repository

### Install the Compilers

On Ubuntu or Debian-based Linux distributions:

```bash
sudo apt update
sudo apt install g++ rustc
```

Verify the installation:

```bash
g++ --version
rustc --version
```

### Download the Source Code

You can download the repository using **Code → Download ZIP** or clone it using Git.

```bash
git clone https://github.com/gateandkernel/rust-vs-cpp.git
cd rust-vs-cpp
```

## Running the Examples

### Chapter 5 — Ownership

Compile and run the ownership example.

```bash
rustc 05-owner.rs -o owner
./owner
```

Expected output:

```text
100
```

This example demonstrates how ownership of a heap allocation moves from one variable to another.

### Chapter 5 — Ownership Transfer Error

Compile the following example:

```bash
rustc 05-moved-error.rs
```

Expected compiler error:

```text
error[E0382]: borrow of moved value
```

The compilation failure is intentional. It demonstrates how Rust prevents access through a variable after its value has been moved.

### Chapter 6 — Borrowing and References

```bash
rustc 06-borrow.rs -o borrow
./borrow
```

Expected output:

```text
100
100
```

The function accesses the original value through a shared reference without taking ownership.

### Chapter 7 — Memory Safety

The C++ example demonstrates a use-after-free error, which results in undefined behavior if executed.

The corresponding Rust example demonstrates how the compiler rejects access to a value after ownership has been consumed.

```bash
rustc 07-drop-error.rs
```

Expected compiler error:

```text
error[E0382]
```

### Chapter 8 — Object-Oriented Programming

These examples compare a C++ class with a Rust struct and implementation block.

Both examples define a sensor with a read operation.

They are code fragments and do not contain a standalone main function.

### Chapter 11 — Memory-Mapped I/O

These examples demonstrate low-level hardware register access using volatile operations in C++ and Rust.

They illustrate concepts used in:

- Embedded systems
- Bare-metal programming
- Microcontroller firmware
- Device drivers
- FPGA-based processor systems

## Important Safety Notes

- Some examples intentionally fail to compile as part of the learning process.
- The C++ use-after-free example is provided for educational review only. Do not execute it.
- The MMIO examples contain illustrative hardware addresses.
- Do not execute the MMIO examples on a desktop computer, WSL, or an unverified hardware platform.
- Always consult the target microcontroller's reference manual before accessing hardware registers.

Files with a `.txt` extension are provided as reference material.

## Related Topics

- Systems Programming
- Memory Management
- Computer Architecture
- Embedded Systems
- Bare-Metal Programming
- Microcontrollers
- FPGA
- RISC-V
- Hardware and Software Interaction

## About Gate & Kernel

Gate & Kernel explores how computers work, from digital logic gates and processor architecture to operating system kernels and systems programming.

Our tutorials combine theoretical explanations, practical demonstrations, and source code examples to make complex engineering concepts easier to understand.

## More Tutorials

- [ICSTutorial — Electronics and Computer Engineering Tutorials](https://icstutorial.com/)
- [Gate & Kernel — GitHub Repositories](https://github.com/gateandkernel)

## Feedback

If you find an error or have a suggestion for improving these examples, please open an issue.

If this repository helps you learn, consider giving it a star.

---

**Gate & Kernel — From Logic Gates to Operating System Kernels**
