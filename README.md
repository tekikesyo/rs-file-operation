# rs-file-operation

[![PyPI version](https://shields.io/pypi/v/rs-file-operation.svg)](https://pypi.org/project/rs-file-operation/)
[![PyPI downloads](https://shields.io/pypi/dm/rs-file-operation.svg)](https://pypi.org/project/rs-file-operation/)
[![Python versions](https://shields.io/pypi/pyversions/rs-file-operation.svg)](https://pypi.org/project/rs-file-operation/)
[![GitHub stars](https://shields.io/github/stars/tekikesyo/rs-file-operation.svg)](https://github.com/tekikesyo/rs-file-operation/stargazers)
[![License](https://shields.io/github/license/tekikesyo/rs-file-operation.svg)](https://github.com/tekikesyo/rs-file-operation/blob/main/LICENSE)
[![Built with Rust](https://shields.io/badge/Built%20with-Rust-orange?logo=rust)](https://www.rust-lang.org/)


**Blazing-fast file and archive operations for Python, powered by Rust and PyO3.**

Up to **15.77x faster** than Python's standard library (`zipfile`, `tarfile`, `shutil`) on slow network filesystems (NAS) and multi-core CPUs — with built-in **GBK/GB18030 encoding support** and **Zip-Slip / Tar-Slip security protection**.

---

## ⚡ Why `rs-file-operation`?

Python's built-in file and archive modules are single-threaded and bottlenecked by the GIL and sequential syscall overhead—especially painful when dealing with thousands of small files over network filesystems (NAS/NFS/SMB).

`rs-file-operation` offloads heavy I/O and compression workloads to native multi-threaded Rust:

* 🚀 **Multi-threaded Speed**: Parallel extraction, archiving, and directory copying that saturates multi-core CPUs and high-latency NAS I/O queues.
* 🌏 **Seamless Chinese Encoding**: Native `GBK` / `GB18030` filename decoding for legacy Windows archives without garbled characters (`乱码`).
* 🛡️ **Secure by Default**: Built-in **Zip-Slip** and **Tar-Slip** path traversal protection to prevent malicious archive exploits.
* 📦 **Auto-Format Detection**: Automatically detects `gzip`, `bzip2`, `xz`, and `zstd` tarballs via magic bytes.
* 🐍 **First-Class DX**: Zero runtime dependencies, pre-built `manylinux_2_28` wheels, and full `.pyi` type stubs for IDE autocompletion.

---

## 📊 Benchmark (Slow NAS)

Tested on a high-latency network filesystem (NAS) with a **27.0 MB archive containing 3,789 small files** (69.3 MB extracted), comparing `rs-file-operation` (16 threads) against Python 3.11 standard library:

| Operation | `rs-file-operation` | Python `stdlib` | Speedup |
| :--- | :---: | :---: | :---: |
| **Create `tar.gz`** (`tar_create` vs `tarfile.open w:gz`) | **1.197s** | 18.877s | **🚀 15.77x** |
| **Copy directory** (`copy` vs `shutil.copytree`) | **7.887s** | 56.274s | **⚡ 7.14x** |
| **Extract `tar`** (`tar_extract` vs `tarfile.extractall`) | **7.839s** | 38.346s | **⚡ 4.89x** |
| **Extract `tar.gz`** (`tar_extract` vs `tarfile.extractall`) | **7.873s** | 37.534s | **⚡ 4.77x** |
| **Create `zip`** (`zip_create` vs `zipfile.write`) | **1.883s** | 8.006s | **⚡ 4.25x** |
| **Extract `zip`** (`zip_extract` vs `zipfile.extractall`) | **5.500s** | 22.855s | **⚡ 4.16x** |

> **Honest Engineering Note:** Sub-second operations (`move_path`, `walk`, `dir_size`, single-file copy) show negligible speedup over Python's stdlib because they are strictly bound by filesystem metadata or single-disk I/O limits.

---

## 🔄 Drop-in Style Migration

Replace slow standard library calls with clean, one-line functions:

```python
# ❌ Before: Python stdlib (~18.88s on NAS)
import tarfile
with tarfile.open("/data/out.tar.gz", "w:gz") as tar:
    tar.add("/data/src")

# ✅ After: rs-file-operation (~1.20s — 15.77x faster!)
import rs_file_operation as rsf
rsf.tar_create("/data/src", "/data/out.tar.gz")
```

---

## 📦 Installation

```bash
pip install rs-file-operation
```

**Requirements:**
* Python `>= 3.11`
* Linux `x86_64` (`manylinux_2_28` compatible)

---

## 🚀 Quick Start

```python
import rs_file_operation as rsf

# 1. Zip Archives (with optional GBK encoding for Chinese filenames)
n = rsf.zip_extract("/data/a.zip", "/data/out")
n = rsf.zip_extract("/data/chinese.zip", "/data/out", encoding="gbk")
n = rsf.zip_create("/data/src", "/data/out.zip", arc_prefix="myapp")

# 2. Tar Archives (gzip / bzip2 / xz / zstd auto-detected by magic bytes)
n = rsf.tar_extract("/data/a.tar.gz", "/data/out")
n = rsf.tar_create("/data/src", "/data/out.tar.gz", format="pax")

# 3. Gzip Single-File Compression
rsf.gzip_compress("/data/a.log", "/data/a.log.gz")
rsf.gzip_decompress("/data/a.log.gz", "/data/a.log")

# 4. High-Speed File Operations
n = rsf.copy("/data/src", "/data/dest")
rsf.move_path("/data/a", "/data/b")
rsf.remove("/data/tmp")
files = rsf.walk("/data/src")
size = rsf.dir_size("/data/src")

# 5. Single & Batch Hashing
md5 = rsf.file_md5("/data/a.bin")
sha = rsf.file_sha256("/data/a.bin")
results = rsf.batch_md5(["/data/a.bin", "/data/b.bin"])
```

---

## 📚 API Reference

| Category | Functions | Notes |
| :--- | :--- | :--- |
| **Zip** | `zip_extract`, `zip_create` | Supports `encoding` (e.g., `"gbk"`, `"gb18030"`) & `arc_prefix` |
| **Tar** | `tar_extract`, `tar_create` | `format="pax" \| "gnu" \| "ustar"` (default `"pax"`), auto-detects compression |
| **Gzip** | `gzip_compress`, `gzip_decompress` | Multi-threaded compression support |
| **File Ops** | `copy`, `move_path`, `remove`, `walk`, `dir_size` | Recursive directory operations |
| **Hashing** | `file_md5`, `file_sha256`, `batch_md5`, `batch_sha256` | Parallel batch hashing |

> 💡 Full type signatures and detailed docstrings are included in [`rs_file_operation.pyi`](./rs_file_operation.pyi).

---

## 🛠️ Build from Source

Requires Rust toolchain and [`maturin`](https://github.com):

```bash
maturin build --release
```

To build a `glibc 2.28`-compatible wheel for enterprise Linux distributions, run the build inside a `manylinux_2_28` container with Python 3.11 and `maturin`.

---

## 📄 License

Licensed under the [Apache-2.0 License](./LICENSE).
