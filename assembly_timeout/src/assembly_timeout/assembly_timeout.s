.equ CURRENT_SLOT_HEIGHT, 0x0060
.equ MAX_SLOT_HEIGHT, 0x2898

.globl entrypoint
entrypoint:
  ldxdw r2, [r1+MAX_SLOT_HEIGHT]
  ldxdw r1, [r1+CURRENT_SLOT_HEIGHT]
  jle r1, r2, end
  mov64 r0, 1
end:
  exit
