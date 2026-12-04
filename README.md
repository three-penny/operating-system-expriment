# 操作系统课程实验

学号：24301048　姓名：余欣泽

分支 lab1、lab2、lab3、lab4 分别对应独立可执行程序、裸机内核、批处理操作系统、多道程序与协作式调度。

本仓库将已有实验代码按功能步骤重新整理提交；提交时间为本次整理时间。原仓库及原始开发历史保留在 https://github.com/three-penny/Operating-System 。

## 进入环境

先启动 Docker Desktop，在 Windows PowerShell 执行：

```powershell
docker start operating-system-expriment
docker exec -it operating-system-expriment bash
```

进入容器后执行：

```bash
source /root/.bashrc
source /root/.cargo/env
cd /mnt
git switch lab4
make run
make clean
```

切换实验时将 lab4 替换为 lab1、lab2 或 lab3。lab1 的 make run 输出 Hello, world!；lab2 的 Shutdown machine! 是预期关机；lab3 包含故意触发的非法指令和非法存储测试；lab4 输出 ABC 五轮后正常退出。

## 环境依赖

Linux、Rust nightly-2026-05-08、riscv64gc-unknown-none-elf、cargo-binutils/llvm-tools、Python 3、GNU Make、QEMU 11.0.0。本机容器使用 myopeneuler:oslab；Docker 镜像不随 Git 分发。

实验2—4需要 bootloader/opensbi.bin，本机沿用 OpenSBI v1.9 generic 固件，未提交到 Git。固件项目：https://github.com/riscv-software-src/opensbi/releases/tag/v1.9 。

## 检查记录

```bash
git reflog
git pushlog
git log --oneline --all --graph
```

本机已关闭 Git 分页，记录按最新在前显示，向上滚动可查看早期实验。git reflog 显示提交与切换分支；git pushlog 是本机别名，显示逐次推送及提交说明，不显示时间。

Reflog、Git 别名和容器配置属于本机配置，不随 GitHub clone 同步。保留 C:/Users/yxzdt/operating-system-expriment/.git，可保留本次真实的操作记录。

实验4可运行 make verify 和 make verify-edge。源码保留单 hart、整数上下文、协作式调度的实验边界，没有虚拟内存隔离和定时器抢占。
