# 操作系统课程实验

学号：24301048　姓名：余欣泽

分支 lab1、lab2、lab3、lab4、lab5 分别对应独立可执行程序、裸机内核、批处理操作系统、多道程序与协作式调度、分时多任务与抢占式调度。

实验1—4将已有实验代码按功能步骤重新整理提交；提交时间为整理时间。原仓库及原始开发历史保留在 https://github.com/three-penny/Operating-System 。实验5在 lab4 基础上继续分步骤实现。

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
git switch lab5
cd user
make build
cd ../os
make build
make run
cd ..
make verify
make verify-edge
make clean
```

切换实验时将 lab4 替换为 lab1、lab2 或 lab3。lab1 的 make run 输出 Hello, world!；lab2 的 Shutdown machine! 是预期关机；lab3 包含故意触发的非法指令和非法存储测试；lab4 输出 ABC 五轮后正常退出。

## 环境依赖

Linux、Rust nightly-2026-05-08、riscv64gc-unknown-none-elf、cargo-binutils/llvm-tools、Python 3、GNU Make、QEMU 11.0.0。本机容器使用 myopeneuler:oslab；Docker 镜像不随 Git 分发。

实验2—5需要 bootloader/opensbi.bin，本机沿用 OpenSBI v1.9 generic 固件，未提交到 Git。固件项目：https://github.com/riscv-software-src/opensbi/releases/tag/v1.9 。

## 实验5：分时多任务与抢占式调度

计时器按 QEMU virt 实测 10 MHz 换算，目标时间片为 10 ms；讲义的 12.5 MHz 不适用于此环境。通过 legacy SBI 0 设置下一次时钟中断，SupervisorTimer 分支重新设定定时器并轮转到下一个就绪任务。ecall 返回时 sepc 加 4，中断返回时保持 sepc。内核始终保持 S-mode 中断关闭，仅抢占用户态，避免调度器 RefCell 重入。

系统调用 169 返回平台计时器的毫秒值（本课程简化 ABI，并非 Linux gettimeofday 的完整接口）。三个 power 应用计算 3、5、7 的 200000 次幂模 998244353，不主动 yield；sleep 应用查询时间并 yield，直到经过至少 3000 ms。它是轮询让出 CPU，不是阻塞睡眠队列。

`make verify` 检查 ELF 装载范围、三个计算结果、时间换算、四个正常退出及中断计数。打印可能被中断分隔，也不保证各任务严格交替。每个任务最终输出中断次数；短计算程序可能在一个时间片内结束，因此单个任务计数为零不表示失败。

`make verify-edge` 在临时副本运行：两个无 ecall/yield 的任务在共享内存握手20轮、检查不同寄存器哨兵；关闭定时器后握手必须超时；单任务持续计时；非法指令后另一任务继续计时。共享地址 0x80500000 仅供测试，正式应用不使用。验证不修改仓库内的应用源码。

当前限制：单 hart，无分页隔离，不保存浮点或向量上下文；未实现内核抢占与阻塞睡眠。报告和截图保存在本地交付目录，不推送到代码分支。

## 检查记录

```bash
git reflog
git pushlog
git log --oneline --all --graph
```

本机已关闭 Git 分页，记录按最新在前显示，向上滚动可查看早期实验。git reflog 显示提交与切换分支；git pushlog 是本机别名，显示逐次推送及提交说明，不显示时间。

Reflog、Git 别名和容器配置属于本机配置，不随 GitHub clone 同步。保留 C:/Users/yxzdt/operating-system-expriment/.git，可保留本次真实的操作记录。

实验4可运行 make verify 和 make verify-edge。源码保留单 hart、整数上下文、协作式调度的实验边界，没有虚拟内存隔离和定时器抢占。
