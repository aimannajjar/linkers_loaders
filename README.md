## Linkers and Loaders Project 

This project implements the conceptual linker from John Levine's [Linkers and Loaders](https://a.co/d/0ieddiWc) book. The book explains linking and loading very well and provides a roadmap for implementing a conceptual linker in Perl. This project implements concepts introduced through Chapter 6 in Rust. I am sharing it for anyone going through the book and is curious to see how others are doing it.


### Example usage:
```sh
cargo run -- -l ./example/library.a ./example/object.o

# or (after cargo build):
./linker -l library.a ./object.o
```


The book does an excellent job of teaching how linkers work, so much that after Chapter 6, I've decided to shift my focus to linking real ELF files (you still need to read the ELF specification, but you will read it with ease having read the book). This WIP effort is available on the [elf](https://github.com/aimannajjar/linkers_loaders/tree/elf) branch if you're interested in following along.

* Note: The book's [companion website](https://linker.iecc.com/) also offers a partial implementation for concepts through Chapter 4 in Perl.
