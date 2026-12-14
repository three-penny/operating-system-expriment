# 操作系统课程实验

学号：24301048　姓名：余欣泽

分支lab1—lab6依次对应独立可执行程序、裸机内核、批处理、多道程序与协作调度、抢占调度、内存管理与地址空间隔离。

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
git switch lab6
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

实验2—6需要 bootloader/opensbi.bin，本机沿用 OpenSBI v1.9 generic 固件，未提交到 Git。固件项目：https://github.com/riscv-software-src/opensbi/releases/tag/v1.9 。

## 实验6：内存管理

lab6基于lab5实现。`make run`启动11个应用，其中9个正常退出、2个故意触发页故障并被终止，最后正常关机。`make verify`校验全部运行结果；`make verify-edge`在临时副本执行额外测试。切回lab5后可运行原来的四应用实验。

实现分为七个阶段：内核堆；地址类型和物理帧；Sv39页表；内核与ELF地址空间；跳板和分页任务切换；新测试应用；完整验证与运行说明。每阶段真实提交并单独推送。早期阶段只运行内存自测，因为3 MiB堆已覆盖实验5固定应用槽位；完成ELF地址空间后恢复应用执行。

内核堆大小为0x300000，由buddy_system_allocator 0.6管理；物理页4 KiB，从ceil(ekernel)分配到0x80800000。FrameTracker在Drop时归还页帧，再分配时清零。地址类型区分VA、PA、VPN、PPN，Sv39采用三级512项页表。撤销映射不会创建新页表，空叶子查询返回None。

内核代码RX、只读数据R、数据/BSS/剩余RAM为RW，均无U权限。每个应用有独立页表，ELF入口统一为VA 0，PT_LOAD按实际地址和文件长度复制，BSS由新页清零。用户栈和内核栈均有未映射保护页。TRAMPOLINE位于最高页，用户与内核页表映射到同一物理页；TrapContext位于其下一页，仅监督态可访问。切换satp后执行sfence.vma，首次用户执行前同步指令缓存。

sys_write按用户页表逐页检查V/U/R，拒绝溢出、非规范地址、未映射页及仅内核可访问的页。验证完整缓冲区后按字节输出，支持UTF-8字符跨页，不直接解引用用户虚拟地址。系统调用号沿用课程简化ABI。

新增应用：04/05使用同一VA保存不同标记，检查BSS清零和抢占后数据/栈保持；06让中文首字符跨越页边界；07测试无效输出缓冲区；08写只读代码页，预期StorePageFault；09读内核地址，预期LoadPageFault；10验证其他任务故障后仍可运行。保留原power_3/5/7和三秒sleep测试。故障输出属于测试通过所需现象。

边界验证包括单任务定时返回、无yield汇编循环中的不同寄存器哨兵、TrapContext保护、栈不可执行、栈保护页、物理页完全耗尽后的回收，以及重复释放/低于分配范围的释放拒绝。测试修改只发生在临时目录。完整QEMU日志位于os/target/riscv64gc-unknown-none-elf/release/qemu-output.txt，执行clean后删除。

相对讲义的修正：零地址ceil避免下溢；回收检查下界；页表查询确认有效叶子；ELF复制处理页内偏移并计算所有段的最大结束地址；输出检查用户权限并支持跨页中文。沿用10 MHz实际计时频率和新版Rust属性语法，生成汇编仍放在Cargo OUT_DIR。

限制：单hart、内核不允许嵌套中断，仅保存整数寄存器；无交换、按需分页、共享内存API、用户堆系统调用或进程创建。任务退出后停止调度，其地址空间保留到任务管理器销毁/系统关机；映射撤销和MemorySet/FrameTracker销毁的回收已单独测试。ELF加载面向本仓库构建的受信应用。报告和截图仅保存本地。

## 实验5（切换至lab5运行）：分时多任务与抢占式调度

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
