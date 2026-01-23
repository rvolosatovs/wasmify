use anyhow::{anyhow, bail};

const GENERAL_PURPOSE_REGISTERS: u32 = 31;
const FLOATING_POINT_REGISTERS: u32 = 31;

const STACK_POINTER: u32 = GENERAL_PURPOSE_REGISTERS + FLOATING_POINT_REGISTERS;
const MAX_STACK: u32 = 65535;

pub fn translate<T>(
    cx: &mut T,
    buf: &[u8],
    addr: u64,
    bl: for<'a, 'b> fn(
        &mut T,
        &'b mut wasm_encoder::InstructionSink<'a>,
        u64,
    ) -> anyhow::Result<&'b mut wasm_encoder::InstructionSink<'a>>,
) -> anyhow::Result<Vec<u8>> {
    use wasm_encoder::*;

    let mut module = Module::new();

    let mut types = TypeSection::new();
    types.ty().function([], [ValType::I64]);

    let mut functions = FunctionSection::new();
    functions.function(0);

    let mut globals = GlobalSection::new();
    // General-purpose registers
    for i in 0..=30 {
        debug_assert_eq!(globals.len(), i);
        globals.global(
            GlobalType {
                val_type: ValType::I64,
                mutable: true,
                shared: false,
            },
            &ConstExpr::i64_const(0),
        );
    }

    // Floating-point registers
    for i in 0..=30 {
        debug_assert_eq!(globals.len(), GENERAL_PURPOSE_REGISTERS + i);
        globals.global(
            GlobalType {
                val_type: ValType::F64,
                mutable: true,
                shared: false,
            },
            &ConstExpr::f64_const((0.).into()),
        );
    }

    debug_assert_eq!(globals.len(), STACK_POINTER);
    // Stack pointer
    globals.global(
        GlobalType {
            val_type: ValType::I64,
            mutable: true,
            shared: false,
        },
        &ConstExpr::i64_const(MAX_STACK.into()),
    );

    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 2,
        maximum: Some(2),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });

    let mut exports = ExportSection::new();
    exports.export("main", ExportKind::Func, 0);

    let mut code = CodeSection::new();
    let mut main = Function::new([]);
    for ins in bad64::disasm(buf, addr) {
        let ins = ins.map_err(|err| anyhow!(err).context("failed to decode instruction"))?;
        main.instructions().isa_instruction(cx, &ins, bl)?;
    }
    main.instructions().end();
    code.function(&main);

    module
        .section(&types)
        .section(&functions)
        .section(&memories)
        .section(&globals)
        .section(&exports)
        .section(&code);

    Ok(module.finish())
}

pub(crate) trait ImmExt {
    fn as_i64(&self) -> i64;

    fn try_as_u64(&self) -> anyhow::Result<u64>;
}

impl ImmExt for bad64::Imm {
    fn as_i64(&self) -> i64 {
        match self {
            Self::Signed(v) => *v,
            Self::Unsigned(v) => *v as _,
        }
    }

    fn try_as_u64(&self) -> anyhow::Result<u64> {
        match self {
            Self::Signed(v) => (*v).try_into().map_err(Into::into),
            Self::Unsigned(v) => Ok(*v),
        }
    }
}

trait InstructionSinkExt {
    fn isa_load_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self>;
    fn isa_store_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self>;

    fn isa_instruction<'a, 'b, T>(
        &'a mut self,
        cx: &'b mut T,
        ins: &bad64::Instruction,
        bl: fn(&'b mut T, &'a mut Self, u64) -> anyhow::Result<&'a mut Self>,
    ) -> anyhow::Result<&'a mut Self>;
}

impl InstructionSinkExt for wasm_encoder::InstructionSink<'_> {
    fn isa_load_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self> {
        use bad64::Reg::*;

        match reg {
            SP => Ok(self.global_get(STACK_POINTER)),
            XZR | WZR => Ok(self.i64_const(0)),
            X0 | W0 => Ok(self.global_get(0)),
            X1 | W1 => Ok(self.global_get(1)),
            X2 | W2 => Ok(self.global_get(2)),
            X3 | W3 => Ok(self.global_get(3)),
            X4 | W4 => Ok(self.global_get(4)),
            X5 | W5 => Ok(self.global_get(5)),
            X6 | W6 => Ok(self.global_get(6)),
            X7 | W7 => Ok(self.global_get(7)),
            X8 | W8 => Ok(self.global_get(8)),
            X9 | W9 => Ok(self.global_get(9)),
            X10 | W10 => Ok(self.global_get(10)),
            X11 | W11 => Ok(self.global_get(11)),
            X12 | W12 => Ok(self.global_get(12)),
            X13 | W13 => Ok(self.global_get(13)),
            X14 | W14 => Ok(self.global_get(14)),
            X15 | W15 => Ok(self.global_get(15)),
            X16 | W16 => Ok(self.global_get(16)),
            X17 | W17 => Ok(self.global_get(17)),
            X18 | W18 => Ok(self.global_get(18)),
            X19 | W19 => Ok(self.global_get(19)),
            X20 | W20 => Ok(self.global_get(20)),
            X21 | W21 => Ok(self.global_get(21)),
            X22 | W22 => Ok(self.global_get(22)),
            X23 | W23 => Ok(self.global_get(23)),
            X24 | W24 => Ok(self.global_get(24)),
            X25 | W25 => Ok(self.global_get(25)),
            X26 | W26 => Ok(self.global_get(26)),
            X27 | W27 => Ok(self.global_get(27)),
            X28 | W28 => Ok(self.global_get(28)),
            X29 | W29 => Ok(self.global_get(29)),
            X30 | W30 => Ok(self.global_get(30)),
            D0 | S0 => Ok(self.global_get(31)),
            D1 | S1 => Ok(self.global_get(32)),
            D2 | S2 => Ok(self.global_get(33)),
            D3 | S3 => Ok(self.global_get(34)),
            D4 | S4 => Ok(self.global_get(35)),
            D5 | S5 => Ok(self.global_get(36)),
            D6 | S6 => Ok(self.global_get(37)),
            D7 | S7 => Ok(self.global_get(38)),
            D8 | S8 => Ok(self.global_get(39)),
            D9 | S9 => Ok(self.global_get(40)),
            D10 | S10 => Ok(self.global_get(41)),
            D11 | S11 => Ok(self.global_get(42)),
            D12 | S12 => Ok(self.global_get(43)),
            D13 | S13 => Ok(self.global_get(44)),
            D14 | S14 => Ok(self.global_get(45)),
            D15 | S15 => Ok(self.global_get(46)),
            D16 | S16 => Ok(self.global_get(47)),
            D17 | S17 => Ok(self.global_get(48)),
            D18 | S18 => Ok(self.global_get(49)),
            D19 | S19 => Ok(self.global_get(50)),
            D20 | S20 => Ok(self.global_get(51)),
            D21 | S21 => Ok(self.global_get(52)),
            D22 | S22 => Ok(self.global_get(53)),
            D23 | S23 => Ok(self.global_get(54)),
            D24 | S24 => Ok(self.global_get(55)),
            D25 | S25 => Ok(self.global_get(56)),
            D26 | S26 => Ok(self.global_get(57)),
            D27 | S27 => Ok(self.global_get(58)),
            D28 | S28 => Ok(self.global_get(59)),
            D29 | S29 => Ok(self.global_get(60)),
            D30 | S30 => Ok(self.global_get(61)),
            reg => bail!("loading register `{reg}` not supported"),
        }
    }

    fn isa_store_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self> {
        use bad64::Reg::*;

        match reg {
            SP => Ok(self.global_set(STACK_POINTER)),
            X0 | W0 => Ok(self.global_set(0)),
            X1 | W1 => Ok(self.global_set(1)),
            X2 | W2 => Ok(self.global_set(2)),
            X3 | W3 => Ok(self.global_set(3)),
            X4 | W4 => Ok(self.global_set(4)),
            X5 | W5 => Ok(self.global_set(5)),
            X6 | W6 => Ok(self.global_set(6)),
            X7 | W7 => Ok(self.global_set(7)),
            X8 | W8 => Ok(self.global_set(8)),
            X9 | W9 => Ok(self.global_set(9)),
            X10 | W10 => Ok(self.global_set(10)),
            X11 | W11 => Ok(self.global_set(11)),
            X12 | W12 => Ok(self.global_set(12)),
            X13 | W13 => Ok(self.global_set(13)),
            X14 | W14 => Ok(self.global_set(14)),
            X15 | W15 => Ok(self.global_set(15)),
            X16 | W16 => Ok(self.global_set(16)),
            X17 | W17 => Ok(self.global_set(17)),
            X18 | W18 => Ok(self.global_set(18)),
            X19 | W19 => Ok(self.global_set(19)),
            X20 | W20 => Ok(self.global_set(20)),
            X21 | W21 => Ok(self.global_set(21)),
            X22 | W22 => Ok(self.global_set(22)),
            X23 | W23 => Ok(self.global_set(23)),
            X24 | W24 => Ok(self.global_set(24)),
            X25 | W25 => Ok(self.global_set(25)),
            X26 | W26 => Ok(self.global_set(26)),
            X27 | W27 => Ok(self.global_set(27)),
            X28 | W28 => Ok(self.global_set(28)),
            X29 | W29 => Ok(self.global_set(29)),
            X30 | W30 => Ok(self.global_set(30)),
            D0 | S0 => Ok(self.global_set(31)),
            D1 | S1 => Ok(self.global_set(32)),
            D2 | S2 => Ok(self.global_set(33)),
            D3 | S3 => Ok(self.global_set(34)),
            D4 | S4 => Ok(self.global_set(35)),
            D5 | S5 => Ok(self.global_set(36)),
            D6 | S6 => Ok(self.global_set(37)),
            D7 | S7 => Ok(self.global_set(38)),
            D8 | S8 => Ok(self.global_set(39)),
            D9 | S9 => Ok(self.global_set(40)),
            D10 | S10 => Ok(self.global_set(41)),
            D11 | S11 => Ok(self.global_set(42)),
            D12 | S12 => Ok(self.global_set(43)),
            D13 | S13 => Ok(self.global_set(44)),
            D14 | S14 => Ok(self.global_set(45)),
            D15 | S15 => Ok(self.global_set(46)),
            D16 | S16 => Ok(self.global_set(47)),
            D17 | S17 => Ok(self.global_set(48)),
            D18 | S18 => Ok(self.global_set(49)),
            D19 | S19 => Ok(self.global_set(50)),
            D20 | S20 => Ok(self.global_set(51)),
            D21 | S21 => Ok(self.global_set(52)),
            D22 | S22 => Ok(self.global_set(53)),
            D23 | S23 => Ok(self.global_set(54)),
            D24 | S24 => Ok(self.global_set(55)),
            D25 | S25 => Ok(self.global_set(56)),
            D26 | S26 => Ok(self.global_set(57)),
            D27 | S27 => Ok(self.global_set(58)),
            D28 | S28 => Ok(self.global_set(59)),
            D29 | S29 => Ok(self.global_set(60)),
            D30 | S30 => Ok(self.global_set(61)),
            reg => bail!("storing register `{reg}` not supported"),
        }
    }

    fn isa_instruction<'a, 'b, T>(
        &'a mut self,
        cx: &'b mut T,
        ins: &bad64::Instruction,
        bl: fn(&'b mut T, &'a mut Self, u64) -> anyhow::Result<&'a mut Self>,
    ) -> anyhow::Result<&'a mut Self> {
        use bad64::{Op::*, *};

        match (ins.op(), ins.operands()) {
            (
                ADD,
                [
                    Operand::Reg {
                        reg: rd,
                        arrspec: None,
                    },
                    Operand::Reg {
                        reg: rn,
                        arrspec: None,
                    },
                    Operand::Imm32 { imm, shift: None } | Operand::Imm64 { imm, shift: None },
                ],
            ) => self
                .isa_load_register(rn)?
                .i64_const(imm.as_i64())
                .i64_add()
                .isa_store_register(rd),
            (
                SUB,
                [
                    Operand::Reg {
                        reg: rd,
                        arrspec: None,
                    },
                    Operand::Reg {
                        reg: rn,
                        arrspec: None,
                    },
                    Operand::Imm32 { imm, shift: None } | Operand::Imm64 { imm, shift: None },
                ],
            ) => self
                .isa_load_register(rn)?
                .i64_const(imm.as_i64())
                .i64_sub()
                .isa_store_register(rd),
            (
                STR,
                [
                    Operand::Reg {
                        reg: rt,
                        arrspec: None,
                    },
                    Operand::MemOffset {
                        reg: rn,
                        offset,
                        mul_vl: false,
                        arrspec: None,
                    },
                ],
            ) => {
                let offset = offset.try_as_u64()?;
                self.isa_load_register(rn)?
                    .i32_wrap_i64()
                    .isa_load_register(rt)?;
                Ok(self.i64_store(wasm_encoder::MemArg {
                    offset,
                    align: 0,
                    memory_index: 0,
                }))
            }
            (
                MOV,
                [
                    Operand::Reg {
                        reg: rd,
                        arrspec: None,
                    },
                    Operand::Imm32 { imm, shift: None } | Operand::Imm64 { imm, shift: None },
                ],
            ) => self.i64_const(imm.as_i64()).isa_store_register(rd),
            (BL, [Operand::Label(label)]) => {
                let label = label.try_as_u64()?;
                bl(cx, self, label)
            }
            (RET, []) => Ok(self.global_get(0).return_()),
            #[cfg(debug_assertions)]
            (op, operands) => {
                eprintln!("unknown operation {op:?} {operands:?}");
                Ok(self)
            }
            #[cfg(not(debug_assertions))]
            (op, operands) => bail!("unknown operation {op:?} {operands:?}"),
        }
    }
}
