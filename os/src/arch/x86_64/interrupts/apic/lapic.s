.equ CPUID_FEATURES, 1
.equ CPUID_LAPIC_BIT, 9

.global lapic_check_support
lapic_check_support:
    push rbx
    mov eax, CPUID_FEATURES
    cpuid
    shr edx, CPUID_LAPIC_BIT
    and edx, 1
    mov eax, edx
    pop rbx
    ret