# rs-file-operation

[中文文档](README.zh-CN.md)

High-performance file operations library implemented in Rust, exposed as the Python extension module `rs_file_operation` via PyO3.

Features:
- Multi-threaded zip/tar/gzip extraction and creation
- GBK/GB18030 filename support for Chinese archives
- Zip-Slip / Tar-Slip path traversal protection
- File copy, move, remove, directory walk and size calculation
- Single-file and batch MD5/SHA256 hashing

## Installation

```bash
pip install rs-file-operation
```

Requirements:
- Python >= 3.11
- Linux x86_64 (manylinux_2_28)

## Quick start

```python
import rs_file_operation as rsf

# Zip
n = rsf.zip_extract("/data/a.zip", "/data/out")
n = rsf.zip_extract("/data/chinese.zip", "/data/out", encoding="gbk")
n = rsf.zip_create("/data/src", "/data/out.zip", arc_prefix="myapp")

# Tar (gzip/bzip2/xz/zstd auto-detected by magic bytes)
n = rsf.tar_extract("/data/a.tar.gz", "/data/out")
n = rsf.tar_create("/data/src", "/data/out.tar.gz", format="pax")

# Gzip
rsf.gzip_compress("/data/a.log", "/data/a.log.gz")
rsf.gzip_decompress("/data/a.log.gz", "/data/a.log")

# File operations
n = rsf.copy("/data/src", "/data/dest")
rsf.move_path("/data/a", "/data/b")
rsf.remove("/data/tmp")
files = rsf.walk("/data/src")
size = rsf.dir_size("/data/src")

# Hashing
md5 = rsf.file_md5("/data/a.bin")
sha = rsf.file_sha256("/data/a.bin")
results = rsf.batch_md5(["/data/a.bin", "/data/b.bin"])
```

## API

- `zip_extract` / `zip_create`
- `tar_extract` / `tar_create` (supports `format="pax" | "gnu" | "ustar"`, default `pax`)
- `gzip_compress` / `gzip_decompress`
- `copy` / `move_path` / `remove` / `walk` / `dir_size`
- `file_md5` / `file_sha256` / `batch_md5` / `batch_sha256`

See `rs_file_operation.pyi` for full type signatures and docstrings.

## Build from source

```bash
maturin build --release
```

For a glibc 2.28-compatible wheel, build inside a `manylinux_2_28` container with Python 3.11 and maturin.

## Performance on slow NAS

Benchmark on a slow NAS (network filesystem): 27.0 MB zip, 3789 files / 69.3 MB extracted, 16 threads for rsf vs single-threaded Python standard library.

| Scenario | rsf | Python stdlib | Speedup |
|---|---:|---:|---:|
| Extract zip (`zip_extract` / `zipfile.extractall`) | 5.500s | 22.855s | **4.16x** |
| Copy directory (`copy` / `shutil.copytree`) | 7.887s | 56.274s | **7.14x** |
| Create zip (`zip_create` / `zipfile.write`) | 1.883s | 8.006s | **4.25x** |
| Extract tar (`tar_extract` / `tarfile.extractall`) | 7.839s | 38.346s | **4.89x** |
| Create tar.gz (`tar_create` / `tarfile.open w:gz`) | 1.197s | 18.877s | **15.77x** |
| Extract tar.gz (`tar_extract` / `tarfile.extractall`) | 7.873s | 37.534s | **4.77x** |

Summary:
- Extraction, directory copy, and archive creation are 3.6x–7.1x faster; directory copy shows the largest gain (7.14x).
- Creating tar.gz is the standout: 1.197s vs 18.877s (**15.77x**) thanks to multi-threaded gzip.
- Sub-second operations (move, walk, directory size, single-file copy) show no advantage; they are limited by filesystem metadata or disk IO.

## License

Apache-2.0. See [LICENSE](LICENSE).
