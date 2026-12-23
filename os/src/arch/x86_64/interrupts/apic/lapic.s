.equ CPUID_FEATURES, 1
.equ CPUID_LAPIC_BIT, 9

.equ IA32_APIC_BASE_MSR, 0x1B
.equ IA32_APIC_BASE_MSR_ENABLE, (1 << 11)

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

.global lapic_get_base
lapic_get_base:
    mov ecx, IA32_APIC_BASE_MSR
    rdmsr
    shl rdx, 32
    or rax, rdx
    and rax, -4096              # Hack way to AND with 0xFFFFF000
    pop rbx
    ret

.global lapic_set_base
# rdi = uint* physical_base_address
lapic_set_base:
    mov eax, edi
    and rax, -4096              # Hack way to AND with 0xFFFFF000
    or eax, IA32_APIC_BASE_MSR_ENABLE
    
    shr rdi, 32
    mov edx, edi
    and edx, 0x0F

    mov ecx, IA32_APIC_BASE_MSR
    wrmsr
    ret