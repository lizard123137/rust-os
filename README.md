# rust-os

This project is an operating system written in rust.

Implemented Features:
- VGA Text Output
- PIC Interrupts
- PS1 Keyboard
- ATA driver **In development**
- FAT32 FS **In development**
- Kernel Mode Shell **In development**

### Running the OS
To run the operating system in `QEMU` simply run:
``` shell
cargo run bios
```

### Creating the disk
The disk that the system uses is a simple file passed to `QEMU`. You can create it with `dd` using:
``` shell
# Warning: be careful using dd, since it can overwrite files
dd if=/dev/zero of=disk.img bs=1M count=10
```

### Resources used during development
Some resources that greatly helped me with learning OS development:
- [OS Dev Wiki](https://wiki.osdev.org/)
- [Minimal-rust-kernel by Philipp Oppermann](https://os.phil-opp.com/minimal-rust-kernel/).