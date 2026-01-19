use anyhow::{anyhow, bail};

const GENERAL_PURPOSE_REGISTERS: u32 = 31;
const FLOATING_POINT_REGISTERS: u32 = 31;

const STACK_POINTER: u32 = GENERAL_PURPOSE_REGISTERS + FLOATING_POINT_REGISTERS;
const MAX_STACK: u32 = 65535;

pub fn translate(buf: &[u8], addr: u64) -> anyhow::Result<Vec<u8>> {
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

    debug_assert_eq!(globals.len(), STACK_POINTER.into());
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
    // Stack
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
        main.instructions().isa_instruction(&ins)?;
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

trait ImmExt {
    fn as_i64(&self) -> i64;

    fn try_as_u64(&self) -> anyhow::Result<u64>;
}

impl ImmExt for bad64::Imm {
    fn as_i64(&self) -> i64 {
        match self {
            bad64::Imm::Signed(v) => *v,
            bad64::Imm::Unsigned(v) => *v as _,
        }
    }

    fn try_as_u64(&self) -> anyhow::Result<u64> {
        match self {
            bad64::Imm::Signed(v) => (*v).try_into().map_err(Into::into),
            bad64::Imm::Unsigned(v) => Ok(*v),
        }
    }
}

trait InstructionSinkExt {
    fn isa_load_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self>;
    fn isa_store_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self>;

    fn isa_instruction(&mut self, ins: &bad64::Instruction) -> anyhow::Result<&mut Self>;
}

impl InstructionSinkExt for wasm_encoder::InstructionSink<'_> {
    fn isa_load_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self> {
        use bad64::*;

        match reg {
            Reg::SP => Ok(self.global_get(STACK_POINTER)),
            Reg::XZR | Reg::WZR => Ok(self.i64_const(0)),
            Reg::X0 | Reg::W0 => Ok(self.global_get(0)),
            Reg::X1 | Reg::W1 => Ok(self.global_get(1)),
            Reg::X2 | Reg::W2 => Ok(self.global_get(2)),
            Reg::X3 | Reg::W3 => Ok(self.global_get(3)),
            Reg::X4 | Reg::W4 => Ok(self.global_get(4)),
            Reg::X5 | Reg::W5 => Ok(self.global_get(5)),
            Reg::X6 | Reg::W6 => Ok(self.global_get(6)),
            Reg::X7 | Reg::W7 => Ok(self.global_get(7)),
            Reg::X8 | Reg::W8 => Ok(self.global_get(8)),
            Reg::X9 | Reg::W9 => Ok(self.global_get(9)),
            Reg::X10 | Reg::W10 => Ok(self.global_get(10)),
            Reg::X11 | Reg::W11 => Ok(self.global_get(11)),
            Reg::X12 | Reg::W12 => Ok(self.global_get(12)),
            Reg::X13 | Reg::W13 => Ok(self.global_get(13)),
            Reg::X14 | Reg::W14 => Ok(self.global_get(14)),
            Reg::X15 | Reg::W15 => Ok(self.global_get(15)),
            Reg::X16 | Reg::W16 => Ok(self.global_get(16)),
            Reg::X17 | Reg::W17 => Ok(self.global_get(17)),
            Reg::X18 | Reg::W18 => Ok(self.global_get(18)),
            Reg::X19 | Reg::W19 => Ok(self.global_get(19)),
            Reg::X20 | Reg::W20 => Ok(self.global_get(20)),
            Reg::X21 | Reg::W21 => Ok(self.global_get(21)),
            Reg::X22 | Reg::W22 => Ok(self.global_get(22)),
            Reg::X23 | Reg::W23 => Ok(self.global_get(23)),
            Reg::X24 | Reg::W24 => Ok(self.global_get(24)),
            Reg::X25 | Reg::W25 => Ok(self.global_get(25)),
            Reg::X26 | Reg::W26 => Ok(self.global_get(26)),
            Reg::X27 | Reg::W27 => Ok(self.global_get(27)),
            Reg::X28 | Reg::W28 => Ok(self.global_get(28)),
            Reg::X29 | Reg::W29 => Ok(self.global_get(29)),
            Reg::X30 | Reg::W30 => Ok(self.global_get(30)),
            Reg::D0 | Reg::S0 => Ok(self.global_get(31)),
            Reg::D1 | Reg::S1 => Ok(self.global_get(32)),
            Reg::D2 | Reg::S2 => Ok(self.global_get(33)),
            Reg::D3 | Reg::S3 => Ok(self.global_get(34)),
            Reg::D4 | Reg::S4 => Ok(self.global_get(35)),
            Reg::D5 | Reg::S5 => Ok(self.global_get(36)),
            Reg::D6 | Reg::S6 => Ok(self.global_get(37)),
            Reg::D7 | Reg::S7 => Ok(self.global_get(38)),
            Reg::D8 | Reg::S8 => Ok(self.global_get(39)),
            Reg::D9 | Reg::S9 => Ok(self.global_get(40)),
            Reg::D10 | Reg::S10 => Ok(self.global_get(41)),
            Reg::D11 | Reg::S11 => Ok(self.global_get(42)),
            Reg::D12 | Reg::S12 => Ok(self.global_get(43)),
            Reg::D13 | Reg::S13 => Ok(self.global_get(44)),
            Reg::D14 | Reg::S14 => Ok(self.global_get(45)),
            Reg::D15 | Reg::S15 => Ok(self.global_get(46)),
            Reg::D16 | Reg::S16 => Ok(self.global_get(47)),
            Reg::D17 | Reg::S17 => Ok(self.global_get(48)),
            Reg::D18 | Reg::S18 => Ok(self.global_get(49)),
            Reg::D19 | Reg::S19 => Ok(self.global_get(50)),
            Reg::D20 | Reg::S20 => Ok(self.global_get(51)),
            Reg::D21 | Reg::S21 => Ok(self.global_get(52)),
            Reg::D22 | Reg::S22 => Ok(self.global_get(53)),
            Reg::D23 | Reg::S23 => Ok(self.global_get(54)),
            Reg::D24 | Reg::S24 => Ok(self.global_get(55)),
            Reg::D25 | Reg::S25 => Ok(self.global_get(56)),
            Reg::D26 | Reg::S26 => Ok(self.global_get(57)),
            Reg::D27 | Reg::S27 => Ok(self.global_get(58)),
            Reg::D28 | Reg::S28 => Ok(self.global_get(59)),
            Reg::D29 | Reg::S29 => Ok(self.global_get(60)),
            Reg::D30 | Reg::S30 => Ok(self.global_get(61)),
            reg => bail!("loading register `{reg}` not supported"),
        }
    }

    fn isa_store_register(&mut self, reg: &bad64::Reg) -> anyhow::Result<&mut Self> {
        use bad64::*;

        match reg {
            Reg::SP => Ok(self.global_set(STACK_POINTER)),
            Reg::X0 | Reg::W0 => Ok(self.global_set(0)),
            Reg::X1 | Reg::W1 => Ok(self.global_set(1)),
            Reg::X2 | Reg::W2 => Ok(self.global_set(2)),
            Reg::X3 | Reg::W3 => Ok(self.global_set(3)),
            Reg::X4 | Reg::W4 => Ok(self.global_set(4)),
            Reg::X5 | Reg::W5 => Ok(self.global_set(5)),
            Reg::X6 | Reg::W6 => Ok(self.global_set(6)),
            Reg::X7 | Reg::W7 => Ok(self.global_set(7)),
            Reg::X8 | Reg::W8 => Ok(self.global_set(8)),
            Reg::X9 | Reg::W9 => Ok(self.global_set(9)),
            Reg::X10 | Reg::W10 => Ok(self.global_set(10)),
            Reg::X11 | Reg::W11 => Ok(self.global_set(11)),
            Reg::X12 | Reg::W12 => Ok(self.global_set(12)),
            Reg::X13 | Reg::W13 => Ok(self.global_set(13)),
            Reg::X14 | Reg::W14 => Ok(self.global_set(14)),
            Reg::X15 | Reg::W15 => Ok(self.global_set(15)),
            Reg::X16 | Reg::W16 => Ok(self.global_set(16)),
            Reg::X17 | Reg::W17 => Ok(self.global_set(17)),
            Reg::X18 | Reg::W18 => Ok(self.global_set(18)),
            Reg::X19 | Reg::W19 => Ok(self.global_set(19)),
            Reg::X20 | Reg::W20 => Ok(self.global_set(20)),
            Reg::X21 | Reg::W21 => Ok(self.global_set(21)),
            Reg::X22 | Reg::W22 => Ok(self.global_set(22)),
            Reg::X23 | Reg::W23 => Ok(self.global_set(23)),
            Reg::X24 | Reg::W24 => Ok(self.global_set(24)),
            Reg::X25 | Reg::W25 => Ok(self.global_set(25)),
            Reg::X26 | Reg::W26 => Ok(self.global_set(26)),
            Reg::X27 | Reg::W27 => Ok(self.global_set(27)),
            Reg::X28 | Reg::W28 => Ok(self.global_set(28)),
            Reg::X29 | Reg::W29 => Ok(self.global_set(29)),
            Reg::X30 | Reg::W30 => Ok(self.global_set(30)),
            Reg::D0 | Reg::S0 => Ok(self.global_set(31)),
            Reg::D1 | Reg::S1 => Ok(self.global_set(32)),
            Reg::D2 | Reg::S2 => Ok(self.global_set(33)),
            Reg::D3 | Reg::S3 => Ok(self.global_set(34)),
            Reg::D4 | Reg::S4 => Ok(self.global_set(35)),
            Reg::D5 | Reg::S5 => Ok(self.global_set(36)),
            Reg::D6 | Reg::S6 => Ok(self.global_set(37)),
            Reg::D7 | Reg::S7 => Ok(self.global_set(38)),
            Reg::D8 | Reg::S8 => Ok(self.global_set(39)),
            Reg::D9 | Reg::S9 => Ok(self.global_set(40)),
            Reg::D10 | Reg::S10 => Ok(self.global_set(41)),
            Reg::D11 | Reg::S11 => Ok(self.global_set(42)),
            Reg::D12 | Reg::S12 => Ok(self.global_set(43)),
            Reg::D13 | Reg::S13 => Ok(self.global_set(44)),
            Reg::D14 | Reg::S14 => Ok(self.global_set(45)),
            Reg::D15 | Reg::S15 => Ok(self.global_set(46)),
            Reg::D16 | Reg::S16 => Ok(self.global_set(47)),
            Reg::D17 | Reg::S17 => Ok(self.global_set(48)),
            Reg::D18 | Reg::S18 => Ok(self.global_set(49)),
            Reg::D19 | Reg::S19 => Ok(self.global_set(50)),
            Reg::D20 | Reg::S20 => Ok(self.global_set(51)),
            Reg::D21 | Reg::S21 => Ok(self.global_set(52)),
            Reg::D22 | Reg::S22 => Ok(self.global_set(53)),
            Reg::D23 | Reg::S23 => Ok(self.global_set(54)),
            Reg::D24 | Reg::S24 => Ok(self.global_set(55)),
            Reg::D25 | Reg::S25 => Ok(self.global_set(56)),
            Reg::D26 | Reg::S26 => Ok(self.global_set(57)),
            Reg::D27 | Reg::S27 => Ok(self.global_set(58)),
            Reg::D28 | Reg::S28 => Ok(self.global_set(59)),
            Reg::D29 | Reg::S29 => Ok(self.global_set(60)),
            Reg::D30 | Reg::S30 => Ok(self.global_set(61)),
            reg => bail!("storing register `{reg}` not supported"),
        }
    }

    fn isa_instruction(&mut self, ins: &bad64::Instruction) -> anyhow::Result<&mut Self> {
        use bad64::*;

        match (ins.op(), ins.operands()) {
            (
                Op::ADD,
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
                Op::SUB,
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
                Op::STR,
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
                Op::MOV,
                [
                    Operand::Reg {
                        reg: rd,
                        arrspec: None,
                    },
                    Operand::Imm32 { imm, shift: None } | Operand::Imm64 { imm, shift: None },
                ],
            ) => self.i64_const(imm.as_i64()).isa_store_register(rd),
            (Op::RET, []) => Ok(self.global_get(0).return_()),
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
