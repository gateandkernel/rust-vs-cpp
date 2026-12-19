# Rust vs C++ — Gate & Kernel · 芯片园地

Nine examples from the tutorial on memory management, performance and hardware control. File numbers match the article chapters.

本仓库收录《Rust 与 C++》教程的 9 个示例，文件名前的数字对应文章章节。两个程序可以直接运行，两个程序故意触发编译错误，其余为阅读示例或代码片段。

## Run the first two examples / 运行两个正常示例

Open a Linux or WSL terminal in the extracted folder with Rust installed. 在解压目录打开已安装 Rust 的 Linux 或 WSL 终端。

```bash
rustc 05-owner.rs -o owner && ./owner
rustc 06-borrow.rs -o borrow && ./borrow
```

The first prints 100 once. The second prints 100 twice. 第一个程序输出一次 100，第二个输出两次。

## Chapter guide / 章节索引

| File | What to expect | 说明 |
| --- | --- | --- |
| [05-owner.rs](05-owner.rs) | Move a Box from a to b | 所有权转移 |
| [05-moved-error.rs](05-moved-error.rs) | Expected compiler error E0382 | 移动后访问原变量，故意报错 |
| [06-borrow.rs](06-borrow.rs) | Read through a shared reference | 共享借用 |
| [07-use-after-free.cpp.txt](07-use-after-free.cpp.txt) | Undefined behavior. Do not run. | 释放后使用，仅供阅读 |
| [07-drop-error.rs](07-drop-error.rs) | Expected compiler error E0382 | drop 后访问，故意报错 |
| [08-sensor.cpp](08-sensor.cpp) | Class definition only | C++ 类定义，无 main |
| [08-sensor.rs](08-sensor.rs) | Struct and implementation only | Rust 结构体和实现块，无 main |
| [11-mmio.cpp.txt](11-mmio.cpp.txt) | C++ register write fragment | 寄存器写入语句应放在函数体内 |
| [11-mmio.rs.txt](11-mmio.rs.txt) | Rust volatile write fragment | Rust 易变写入片段 |

**Chapter 11** uses an illustrative hardware address. Do not run these fragments on a PC, in WSL or on an unverified board. 第十一章的地址仅作示意，请勿在电脑、WSL 或未核对寄存器地址的开发板上运行。

[English tutorials](https://icstutorial.com/) · [中文教程](https://2743.com/)
