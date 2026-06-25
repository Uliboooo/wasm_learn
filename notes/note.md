# WASM

wasm is not register machine. it is **Stack Machine**.

## What is register machine?

x86_64, ARM have registers.

```register
RAX = ?
RBX = ?
RCX = ?
RDX = ?
```

for example, ` 3 + 5`

=>

```
a = 3
b = 5
c = a + b
```

like a x86

```
mov rax, 3
mov rbx, 5
add rax, rbx
```

RAX = 8
RBX = 5

Stack Machine

all is Stack.

3 + 5 is bellow

```
i32.const 3
i32.const 5
i32.add
```

=>

```
[]
[3]
[3,5]
// i32.add
[8]
```

## e.g. Add operator

register machine

```asm
add rax, rbx
```

Operands are written. but operands arren't in stack machine.

`i32.add` pop tow values automatic.

## compare

exmplae: `(2 + 3) * 4`

register machine

```asm
mov rax, 2
mov rbx, 3

add rax, rbx

mov rcx, 4

imul rax, rcx
```

requrie management of register (RAX, RBX, RCX)

Stack machine

```wat
;; []
i32.const 2
;; [2]
i32.const 3
;; [2, 3]
i32.add
;; [5]

i32.const 4
;; [5,4]
i32.mul
;; [20]
```

## Complex expression

`(a + b) * (c + d)`

register machine

```asm
RAX = a
RBX = b
add RAX, RBX

RCX = c
RDX = d
add RCX, RDX

imul RAX, RCX
```

use **4** registers.

stack machine

```wat
local.get 0
local.get 1
i32.add

local.get 2
local.get 3
i32.add

i32.mul
```
