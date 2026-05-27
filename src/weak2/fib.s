.section .text
.global _start

_start:
    movq $10,   %rcx # кол-во итераций
    movq $0,    %rax # fib(0)
    movq $1,    %rbx # fib(1)

 loop:
    movq %rbx,  %rdx # rbx нужен для fib(current + 1), в rdx сохраняем fib(current)
    addq %rax,  %rbx # следующие значение fib(current + 1)
    movq %rdx,  %rax # сохраняем fib(current - 1)
    decq %rcx
    jnz  loop

    movq %rax,   %rdi
    movq $60,    %rax
    syscall