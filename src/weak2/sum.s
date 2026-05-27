.section .text
.global _start

_start:
movq $3,      %rax # использовал для результата sycall-a
movq $5,      %rbx # перемнная
addq %rbx,    %rax # суммируем регистр rbx в rax

movq %rax,    %rdi # загружаем первый аргумент sycall-a exit
movq $60,     %rax # загружаем номер syscall
syscall            # вызываем exit c аргументом суммы