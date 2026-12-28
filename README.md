# 实验七 进程管理

学号：24301048　姓名：余欣泽

本分支从实验六的 e734d96 基线继续，按名称装载应用，实现 PID、内核栈、进程控制块、就绪队列、fork、exec、waitpid、退出与孤儿回收。所有改动分阶段提交；推送后以 GitHub lab7 分支为准。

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

分支为 lab7，远程仓库为 https://github.com/three-penny/operating-system-expriment.git。每个阶段的提交说明带学号 24301048 和姓名 余欣泽。用 git log --oneline 查看提交，用 git reflog show lab7 查看本地引用变动。
