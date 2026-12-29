# Books

This catalog lists the books used by `rs-curriculum`.

Official Rust documentation is cataloged in [official-documentation.md](official-documentation.md). Community articles and unofficial material are cataloged in [external-resources.md](external-resources.md). Source selection rules are defined in [docs/references-policy.md](../docs/references-policy.md).

These books support the curriculum. They do not replace theory, examples, or independent project work.

Subchapter `references.md` files cite a specific chapter or section from these books.

## Core language and systems books

| Book | Authors | URL | Use in this curriculum |
|---|---|---|---|
| Programming Rust, 2nd Edition | Jim Blandy, Jason Orendorff, Leonora F. S. Tindall | [https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/) | Ownership, types, traits, concurrency, I/O, macros, unsafe Rust, and FFI |
| Rust in Action | Tim McNamara | [https://www.rustinaction.com/](https://www.rustinaction.com/) | Systems programming, memory, files, networking, and low-level behavior |
| Rust for Rustaceans | Jon Gjengset | [https://rust-for-rustaceans.com/](https://rust-for-rustaceans.com/) | Intermediate and professional Rust after the language fundamentals |
| Command-Line Rust | Ken Youens-Clark | [https://www.oreilly.com/library/view/command-line-rust/9781098109424/](https://www.oreilly.com/library/view/command-line-rust/9781098109424/) | CLI programs, files, testing, and standard I/O |

## Concurrency and production

| Book | Authors | URL | Use in this curriculum |
|---|---|---|---|
| Rust Atomics and Locks | Mara Bos | [https://marabos.nl/atomics/](https://marabos.nl/atomics/) | Threads, atomics, memory ordering, and lock implementation |
| Zero To Production in Rust | Luca Palmieri | [https://www.zero2prod.com/](https://www.zero2prod.com/) | Production structure, testing, errors, observability, and delivery |

## Chapter orientation

| Chapters | Books most often cited |
|---|---|
| 00–02 | Programming Rust, Rust in Action |
| 03–05 | Programming Rust, Rust for Rustaceans |
| 06 | Programming Rust, Rust Atomics and Locks |
| 07 | Programming Rust, Rust in Action |
| 08 | Official ecosystem documentation first; books only when they add depth |
| 09 | Zero To Production in Rust, Command-Line Rust |
| 10 | Rust for Rustaceans, Rust Atomics and Locks, Rust in Action |

## How citations from this catalog look

```text
Programming Rust, 2nd Edition, Chapter 4, "Ownership"
https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/
Used for the ownership rules introduced in 02.02.
```

Citations use the book title from this catalog, so they trace back here.
