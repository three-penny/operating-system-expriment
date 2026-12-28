# 实验七 进程管理

学号：24301048　姓名：余欣泽

lab7 从实验六的最后一次提交 9b20ae9 创建。实验七先实现用户态系统调用、初始进程、Shell 和标准输入，随后按名称装载应用，实现 PID 分配、内核栈、进程控制块和就绪队列，并通过 fork、exec 和 waitpid 完成进程创建、执行与回收。

## 编译和运行

在课程提供的 Docker 容器内，从仓库根目录执行：

    source /root/.cargo/env
    make clean
    make build
    make verify
    make run

make verify 在 QEMU 中检查父子进程地址隔离、waitpid 退出码、initproc 回收孤儿进程、原有应用、跨页输出和 exec 失败后的 Shell 恢复，并重复运行 fork_test 十次。

交互运行的 Shell 提示符为 >>。可输入 fork_test、orphan_test、00power_3、03sleep 或 06cross_page。按 Ctrl+A，松开后按 X 退出 QEMU。

## Git

GitHub 分支为 [lab7](https://github.com/three-penny/operating-system-expriment/commits/lab7/)。在实验工作目录中运行 git log --oneline 查看提交，运行 git reflog show origin/lab7 查看该目录记录的远程跟踪分支变动。
