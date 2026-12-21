# rs-file-operation

[English](README.md)

高性能文件操作库（Rust 实现），通过 PyO3 暴露为 Python 扩展模块 `rs_file_operation`。

特性：
- 多线程 zip/tar/gzip 解压与打包
- 支持 GBK/GB18030 中文文件名
- Zip-Slip / Tar-Slip 路径穿越防护
- 文件复制、移动、删除、目录遍历与大小统计
- 单文件与批量 MD5/SHA256 校验

## 安装

```bash
pip install rs-file-operation
```

要求：
- Python >= 3.11
- Linux x86_64（manylinux_2_28）

## 快速开始

```python
import rs_file_operation as rsf

# zip
n = rsf.zip_extract("/data/a.zip", "/data/out")
n = rsf.zip_extract("/data/chinese.zip", "/data/out", encoding="gbk")
n = rsf.zip_create("/data/src", "/data/out.zip", arc_prefix="myapp")

# tar（按魔数自动识别 gzip/bzip2/xz/zstd）
n = rsf.tar_extract("/data/a.tar.gz", "/data/out")
n = rsf.tar_create("/data/src", "/data/out.tar.gz", format="pax")

# gzip
rsf.gzip_compress("/data/a.log", "/data/a.log.gz")
rsf.gzip_decompress("/data/a.log.gz", "/data/a.log")

# 文件操作
n = rsf.copy("/data/src", "/data/dest")
rsf.move_path("/data/a", "/data/b")
rsf.remove("/data/tmp")
files = rsf.walk("/data/src")
size = rsf.dir_size("/data/src")

# 哈希
md5 = rsf.file_md5("/data/a.bin")
sha = rsf.file_sha256("/data/a.bin")
results = rsf.batch_md5(["/data/a.bin", "/data/b.bin"])
```

## 主要接口

- `zip_extract` / `zip_create`
- `tar_extract` / `tar_create`（支持 `format="pax" | "gnu" | "ustar"`，默认 `pax`）
- `gzip_compress` / `gzip_decompress`
- `copy` / `move_path` / `remove` / `walk` / `dir_size`
- `file_md5` / `file_sha256` / `batch_md5` / `batch_sha256`

完整类型签名与说明见 `rs_file_operation.pyi`。

## 慢速 NAS 性能对比

在慢速 NAS（网络文件系统）上测试：27.0MB zip，解压后 3789 个文件 / 69.3MB，rsf 16 线程 vs Python 标准库单线程。

| 场景 | rsf | Python 标准库 | 加速比 |
|---|---:|---:|---:|
| 解压 zip（`zip_extract` / `zipfile.extractall`） | 5.500s | 22.855s | **4.16x** |
| 复制目录（`copy` / `shutil.copytree`） | 7.887s | 56.274s | **7.14x** |
| 打包 zip（`zip_create` / `zipfile.write`） | 1.883s | 8.006s | **4.25x** |
| 解压 tar（`tar_extract` / `tarfile.extractall`） | 7.839s | 38.346s | **4.89x** |
| 打包 tar.gz（`tar_create` / `tarfile.open w:gz`） | 1.197s | 18.877s | **15.77x** |
| 解压 tar.gz（`tar_extract` / `tarfile.extractall`） | 7.873s | 37.534s | **4.77x** |

结论：
- 解压、复制目录、打包整体领先 3.6~7.1x，复制目录提升最大（7.14x）。
- 打包 tar.gz 最亮眼：1.197s vs 18.877s，**15.77x**（多线程 gzip）。
- 亚秒场景（移动、遍历、目录大小、单文件复制）无优势，瓶颈在文件系统元数据或磁盘 IO。

## 从源码构建

```bash
maturin build --release
```

如需兼容 glibc 2.28 的 wheel，请在 `manylinux_2_28` 容器中使用 Python 3.11 + maturin 构建。

## 许可证

Apache-2.0，见 [LICENSE](LICENSE)。
