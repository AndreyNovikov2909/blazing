.section .data
msg:
    .string "Hello, World!\n"
    len = . - msg

.section .text
.global _start

_start:
    movq $1,        %rax # https://filippo.io/linux-syscall-table/
    movq $1,        %rdi # пишем в stdout 
    leaq msg(%rip), %rsi # загружаем адрес сообщения в регистр rip
    movq $len,      %rdx # загружаем сколько байт пишем в stdout 
    syscall              # вызываем syscall write

    movq $60,       %rax # exit
    xorq %rdi,      %rdi # код программы
    syscall              # вызываем syscall exit