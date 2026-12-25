//! Long-form project content: prose, design notes, data tables, figures,
//! install snippets and canonical links.
//!
//! Figures are quoted from the projects' own benchmark reports and are marked as
//! such on the page; nothing here is an independent measurement.

use crate::route::Project;

#[derive(Clone, Copy)]
pub struct DataTable {
    pub title: &'static str,
    pub note: &'static str,
    pub caption: &'static str,
    pub headers: [&'static str; 3],
    pub rows: &'static [(&'static str, &'static str, &'static str)],
}

#[derive(Clone, Copy)]
pub struct Figure {
    pub src: &'static str,
    pub alt: &'static str,
    pub caption: &'static str,
}

#[derive(Clone, Copy)]
pub struct CodeExample {
    pub title: &'static str,
    pub note: &'static str,
    pub html: &'static str,
    pub plain: &'static str,
    pub caption: &'static str,
}

pub struct ProjectDetail {
    pub intro: &'static [&'static str],
    pub mechanisms: &'static [(&'static str, &'static str)],
    pub architecture: &'static [(&'static str, &'static str)],
    pub example: Option<CodeExample>,
    pub table: Option<DataTable>,
    pub figures: &'static [Figure],
    pub install_title: &'static str,
    pub install_html: &'static str,
    pub install_plain: &'static str,
    pub install_note: &'static str,
    /// (label, sub-label, href)
    pub links: &'static [(&'static str, &'static str, &'static str)],
    pub platform_note: &'static str,
    pub art_note: &'static str,
}

pub fn get(p: Project) -> &'static ProjectDetail {
    match p {
        Project::Dtact => &DTACT,
        Project::Ensia => &ENSIA,
        Project::Bincode => &BINCODE,
        Project::Rssn => &RSSN,
        Project::CargoSlide => &CARGO_SLIDE,
        Project::Virtue => &VIRTUE,
        Project::Aevia => &AEVIA,
    }
}

static DTACT: ProjectDetail = ProjectDetail {
    intro: &[
        "dtact is a non-preemptive, stackful coroutine runtime. Instead of compiling async code into state machines, it gives every task its own stack and switches between them with hand-written assembly. That one decision makes the rest possible: a suspended task keeps its C stack, so foreign code can suspend and resume it.",
        "Scheduling is a peer-to-peer mesh rather than a global work-stealing queue. Workers exchange work through bounded lock-free mailboxes, so a saturated core deflects its backlog into a neighbouring cache domain instead of contending on one shared structure. That makes it a strong fit for Bag-of-Tasks (BoT) workloads at moderate-to-high load and parallel batch computation.",
        "Contexts are carved out of a pre-allocated arena (ContextPool), which turns spawning into an index allocation, and futures small enough to fit are placed on the fiber's own stack. The project is explicit about the trade-off: a yield is a full register switch, heavier than a stackless runtime, and worth it when the work between yields is substantial or when C has to participate.",
        "Alongside the core scheduler, dtact-util provides async I/O (io, fs, process, signal, stream, timer) with selectable backends: a native lock-free driver (io_uring on Linux, IOCP on Windows, kqueue via mio elsewhere), a tokio wrapper for high-churn short-lived connections, and a standalone sync module.",
    ],
    mechanisms: &[
        (
            "The spawn path",
            "A spawn takes a slot from the context arena, writes the future into the slot's zero-copy buffer and publishes the handle. There is no allocator call and no queue insertion on the critical path.",
        ),
        (
            "Deflection instead of stealing",
            "A full mailbox hands work to a neighbour rather than waiting: each worker pushes to peers and pulls only from its own mailbox, so contention stays inside a cache domain.",
        ),
        (
            "Affinity that is enforced",
            "SameCore pins, SameCCX and SameNUMA confine deflection, Any lets work travel. P2PMesh, Global and Pinned set the runtime default; topology_mode overrides it per fiber.",
        ),
        (
            "Priorities with consequences",
            "Low and High bias the deflection threshold. Critical is never deflected, enters at the front of its worker's queue, and parks rather than migrating when the queue is full.",
        ),
        (
            "Per-architecture switchers",
            "Assembly context switches for x86_64, AArch64 (with unified BTI/PAC), RISC-V and LoongArch, with variants that skip floating-point state or switch across threads.",
        ),
        (
            "Stack safety levels",
            "Safety0 performs no overflow check, Safety1 checks a canary at termination, Safety2 checks at every suspension. Trips are counted, and named fibers appear in diagnostics.",
        ),
    ],
    architecture: &[
        (
            "src/dta_scheduler.rs",
            "Decentralized P2P mesh scheduler, bounded lock-free mailboxes, and work-deflection logic.",
        ),
        (
            "src/context_switch.rs",
            "Hand-written assembly context switchers for x86_64, AArch64 (with BTI/PAC), RISC-V, and LoongArch (float/no-float, same-thread/cross-thread).",
        ),
        (
            "src/memory_management.rs",
            "Pre-allocated lock-free ContextPool arena, zero-copy future placement, and canary stack guards.",
        ),
        (
            "src/future_bridge.rs & src/c_ffi.rs",
            "Rust Future polling bridge and C/C++ FFI bindings (dtact.h, dtact.hpp generated via cbindgen).",
        ),
        (
            "dtact-macros/",
            "Procedural macros #[dtact_init], #[task], and #[export_fiber] exposing all 7 spawn-time knobs.",
        ),
        (
            "dtact-util/",
            "Async I/O (io, fs, process, signal, stream, timer) with selectable native, tokio, and sync backends plus C ABI (dtact_util.h).",
        ),
        (
            "benches/ & fuzz/ & tests/",
            "7 Criterion benchmark suites (including NUMA cost model), libFuzzer targets, plus Loom and proptest concurrency tests.",
        ),
    ],
    example: Some(CodeExample {
        title: "rust — examples/rust_async.rs",
        note: "stackful fibers",
        html: "use dtact::{dtact_await, dtact_init, spawn, task, yield_now};\n\n#[task(priority = <span class=\"s\">\"Normal\"</span>, kind = <span class=\"s\">\"Compute\"</span>, stack = <span class=\"s\">\"256K\"</span>)]\nasync fn worker(id: u32) {\n    for i in 0..3 {\n        println!(<span class=\"s\">\"[Fiber {id}] step {i}\"</span>);\n        yield_now().await;\n    }\n}\n\n#[dtact_init(workers = 4, stack = <span class=\"s\">\"256K\"</span>, capacity = <span class=\"s\">\"1024\"</span>)]\nfn main() {\n    let handles: Vec&lt;_&gt; = (0..5).map(|i| spawn(worker(i))).collect();\n    for h in handles {\n        dtact_await(h);\n    }\n}",
        plain: "use dtact::{dtact_await, dtact_init, spawn, task, yield_now};\n\n#[task(priority = \"Normal\", kind = \"Compute\", stack = \"256K\")]\nasync fn worker(id: u32) {\n    for i in 0..3 {\n        println!(\"[Fiber {id}] step {i}\");\n        yield_now().await;\n    }\n}\n\n#[dtact_init(workers = 4, stack = \"256K\", capacity = \"1024\")]\nfn main() {\n    let handles: Vec<_> = (0..5).map(|i| spawn(worker(i))).collect();\n    for h in handles {\n        dtact_await(h);\n    }\n}",
        caption: "Each #[task] fiber runs on its own 256 KiB stack in the pre-allocated ContextPool and can yield cooperatively across Rust or C frames.",
    }),
    table: Some(DataTable {
        title: "Measured performance",
        note: "project benchmarks",
        caption: "Criterion benchmarks from benches/scheduler_efficiency.rs: 4-core x86_64, 4 workers per runtime, 50 samples of 5 s after a 2 s warm-up. Per-task cost is total time divided by N, read from the published charts.",
        headers: ["Workload", "dtact", "Note"],
        rows: &[
            ("Spawn + join, N = 1,000", "≈195 ns per task", "≈5.3× cheaper than Tokio"),
            ("Spawn + join, N = 100,000", "≈450 ns per task", "advantage narrows with batch size"),
            ("Hot-core deflection", "ahead at both extremes", "dips near N ≈ 4,000–16,000"),
            ("Yield cost", "full register switch", "stackful by design — amortise the work"),
        ],
    }),
    figures: &[Figure {
        src: "/assets/img/bench/spawn_join.png",
        alt: "Two charts: per-task spawn and join cost in nanoseconds for dtact and Tokio from N=1,000 to 100,000, and the ratio between them.",
        caption: "Spawn + join: median per-task cost in nanoseconds, and Tokio's cost divided by dtact's. Above 1.0 means dtact is faster.",
    }],
    install_title: "shell — cargo",
    install_html: "<span class=\"c\"># the runtime</span>\ncargo add dtact\n\n<span class=\"c\"># async I/O on the same scheduler</span>\ncargo add dtact-util",
    install_plain: "cargo add dtact\ncargo add dtact-util",
    install_note: "The C API ships as dtact.h; dtact-util exposes io, fs, process, signal, stream and timer through the same ABI, with io_uring, IOCP and kqueue backends.",
    links: &[
        ("crates.io", "dtact", "https://crates.io/crates/dtact"),
        ("docs.rs", "API reference", "https://docs.rs/dtact"),
        ("Benchmark workflow", "CI report", "https://github.com/Apich-Organization/dtact/actions/workflows/benchmark.yml"),
        ("DOI", "10.5281/zenodo.20002105", "https://doi.org/10.5281/zenodo.20002105"),
        ("Preprint DOI", "10.5281/zenodo.20998767", "https://doi.org/10.5281/zenodo.20998767"),
        ("Software Heritage", "archived source", "https://archive.softwareheritage.org/swh:1:dir:62bd3423ead4bec1ae8dea921046e96a7e4a1ebc"),
        ("This Week in Rust", "issue 653", "https://this-week-in-rust.org/blog/2026/05/27/this-week-in-rust-653/"),
        ("OpenSSF Best Practices", "project 12962", "https://www.bestpractices.dev/projects/12962"),
        ("C header", "dtact.h", "https://github.com/Apich-Organization/dtact/blob/main/dtact.h"),
    ],
    platform_note: "x86_64 · AArch64 · RISC-V · LoongArch",
    art_note: "stackful · mesh-scheduled",
};

static ENSIA: ProjectDetail = ProjectDetail {
    intro: &[
        "Ensia (OLLVM-Next) is an LLVM-based obfuscation framework that continues the Hikari lineage with a transformation engine rebuilt for LLVM 21 and later (including LLVM 22 and 23+). It targets Linux, Windows (MSVC, clang-cl, MinGW), macOS, iOS and Android, with first-class support for x86_64, AArch64 and i386.",
        "The design rejects the virtualizer's single point of failure. There is no central interpreter to devirtualise; fifteen passes (ANTIHOOK, ACDOBF, FCO, ADB, STRCRY, CONSTENC, SUBOBF, MBAOBF, SPLIT, BCF, CSM, CFF, VOBF, INDIBRAN, and FUNCWRA) are interleaved across a twelve-stage non-linear cascade, so the output of each pass is the input of the next and an analyst has to survive the composition rather than defeat one mechanism.",
        "Four built-in presets (low, mid, high, max) and structured TOML policies (ensia.toml) let teams balance protection strength against code size and compile time. Integration works with both Clang (-fpass-plugin, or -Xclang -load with -mllvm) and Rust (rustc -Z llvm-plugins -C passes=ensia).",
        "Support is tiered rather than claimed uniformly: Linux and Windows on x86_64 and AArch64 are release blockers (Tier 0), macOS and FreeBSD follow (Tier 1), and the rest — OpenBSD, iOS, Android, RISC-V, i386 — is best-effort with issue response only (Tier 2). Across 79 crackme benchmark targets, the cascade raises symbolic execution timeouts and state explosion dramatically.",
    ],
    mechanisms: &[
        (
            "Cascade order, not a pass list",
            "Anti-hook and anti-class-dump run first, then wrappers and call obfuscation, then the per-function loop, then a second constant-encryption phase and branch encryption. Each stage assumes the previous one already ran.",
        ),
        (
            "Per-function loop",
            "Inside the loop the order is fixed: substitution, MBA, block splitting, bogus control flow, then either the chaos state machine or classic flattening, then vector lifting. Splitting before flattening is what forces MBA expressions across block boundaries.",
        ),
        (
            "Two-phase constant encryption",
            "Programmer literals are encrypted before the CFG is rewritten, and the state constants produced by BCF, CSM and CFF are encrypted afterwards, so the keys themselves are not left in the clear.",
        ),
        (
            "Cleanup and symbol scrambling",
            "Temporary sentinels are erased, DWARF and COMDATs are stripped, the translation-unit path is anonymised, and internal symbols are rewritten to hashed names.",
        ),
        (
            "Policy engine",
            "Ordered rules match module paths and function symbols with regular expressions; the first match wins, so a hot function can be excluded while the rest of the binary is treated at full strength.",
        ),
        (
            "Toolchain integration",
            "The pass plugin loads through clang's -fpass-plugin or rustc's -Z llvm-plugins. Configuration is discovered from ensia.toml, ENSIA_CONFIG or -mllvm, and presets run from low to max.",
        ),
    ],
    architecture: &[
        (
            "obfuscation/Obfuscation.cpp & ObfConfig.cpp",
            "12-stage cascading pass pipeline, TOML configuration loader (ensia.toml), preset profiles, and regex policy engine.",
        ),
        (
            "obfuscation/ChaosStateMachine.cpp & Flattening.cpp",
            "Q32 fixed-point logistic-map Chaos State Machine (2³² state space) with cellular-automaton attractors and branchless CFF fallback.",
        ),
        (
            "obfuscation/MBAObfuscation.cpp & Substitution.cpp",
            "42 multivariate non-linear MBA identities over Z/(2^n)Z, contextual barriers, and algebraic instruction substitution.",
        ),
        (
            "obfuscation/AntiHooking.cpp & AntiDebugging.cpp",
            "Entry prologue guards, direct raw syscalls (/proc/self/status, prctl), hardware debug register checks, and data-flow entanglement.",
        ),
        (
            "obfuscation/StringEncryption.cpp & ConstantEncryption.cpp",
            "Vernam OTP + Rijndael GF(2⁸) string stubs with exit zeroization, plus two-phase MBA k-share and 4-round Feistel constant encryption.",
        ),
        (
            "obfuscation/VectorObfuscation.cpp & IndirectBranch.cpp",
            "128/256/512-bit SIMD lifting with lane permutations and Knuth multiplicative encrypted jump tables.",
        ),
        (
            "obfuscation/RustCompat.cpp & compat/llvm22..23/",
            "Rust frontend plugin compatibility and multi-version LLVM 21–23+ shims.",
        ),
        (
            "benchmark/ & ctf/",
            "8 cryptographic benchmark domains, 3 evaluation harnesses, and the official crackme challenge suite.",
        ),
    ],
    example: Some(CodeExample {
        title: "toml — ensia.toml",
        note: "preset + passes",
        html: "[global]\n<span class=\"k\">preset</span> = <span class=\"s\">\"mid\"</span>\n\n[passes.bcf]\n<span class=\"k\">enabled</span> = true\n<span class=\"k\">probability</span> = 60\n<span class=\"k\">entropy_chain</span> = true\n\n[passes.string_encryption]\n<span class=\"k\">enabled</span> = true\n<span class=\"k\">anti_dump</span> = true\n\n[passes.chaos_state_machine]\n<span class=\"k\">enabled</span> = true\n<span class=\"k\">warmup</span> = 128",
        plain: "[global]\npreset = \"mid\"\n\n[passes.bcf]\nenabled = true\nprobability = 60\nentropy_chain = true\n\n[passes.string_encryption]\nenabled = true\nanti_dump = true\n\n[passes.chaos_state_machine]\nenabled = true\nwarmup = 128",
        caption: "Ensia discovers ./ensia.toml automatically, or via ENSIA_CONFIG and -mllvm -ensia-config; individual pass tables override the base preset.",
    }),
    table: Some(DataTable {
        title: "Measured expansion",
        note: "project benchmarks",
        caption: "Mean binary code footprint expansion under the maximum profile, by cryptographic domain, across eight domains. Individual binaries range from 5.57× (ML-KEM-768) to 139.19× (RSA-2048).",
        headers: ["Domain", "Mean expansion", "Note"],
        rows: &[
            ("Post-quantum (PQC)", "5.6×", "smallest footprint"),
            ("Lightweight / AEAD", "39.0×", "—"),
            ("Block cipher", "48.2×", "—"),
            ("Hash / digest", "48.5×", "—"),
            ("Stream cipher", "50.2×", "—"),
            ("MAC / authenticator", "55.6×", "—"),
            ("KDF / password", "64.1×", "—"),
            ("Asymmetric / PKC", "103.6×", "largest footprint"),
        ],
    }),
    figures: &[Figure {
        src: "/assets/img/bench/size_expansion_light.svg",
        alt: "Horizontal bar chart of binary code size expansion per cryptographic domain, from 5.6x for post-quantum to 103.6x for asymmetric cryptography.",
        caption: "Mean binary footprint expansion by domain, with the minimum and maximum of each domain marked.",
    }],
    install_title: "shell — clang",
    install_html: "<span class=\"c\"># build the pass plugin, then load it</span>\nclang -fpass-plugin=/path/to/libEnsia.so \\\n      -O2 main.c -o main\n\n<span class=\"c\"># pick a preset instead of a full config</span>\nENSIA_PRESET=mid clang -fpass-plugin=/path/to/libEnsia.so \\\n      -O2 main.c -o main",
    install_plain: "clang -fpass-plugin=/path/to/libEnsia.so -O2 main.c -o main\nENSIA_PRESET=mid clang -fpass-plugin=/path/to/libEnsia.so -O2 main.c -o main",
    install_note: "Presets run from low to max. Configuration is discovered from ./ensia.toml, ENSIA_CONFIG, or -mllvm -ensia-config. A Rust frontend plugin is available for cargo builds. Read ETHICS.md before use: this is dual-use tooling.",
    links: &[
        ("Repository", "source + docs", "https://github.com/Apich-Organization/ensia"),
        ("Ethics notice", "read first", "https://github.com/Apich-Organization/ensia/blob/main/ETHICS.md"),
        ("DOI", "10.5281/zenodo.20149843", "https://doi.org/10.5281/zenodo.20149843"),
        ("Software Heritage", "archived source", "https://archive.softwareheritage.org/swh:1:dir:8e603e7611495a327313e6ce0da65b059f168209"),
        ("Crackme challenge", "official competition", "https://github.com/Apich-Organization/ensia#official-crackme-competition"),
        ("Pass reference", "fifteen passes", "https://github.com/Apich-Organization/ensia#comprehensive-pass-suite-15-passes"),
        ("Configuration", "ensia.toml", "https://github.com/Apich-Organization/ensia#4-structured-toml-configuration-ensiatoml"),
    ],
    platform_note: "LLVM 21 · 22 · 23+",
    art_note: "15 passes · 12 stages",
};

static BINCODE: ProjectDetail = ProjectDetail {
    intro: &[
        "bincode-next is the maintained continuation of bincode: a binary encoder and decoder pair that adds no framing, no field names and no padding. The encoded object is at most the size it occupies in memory, and usually less.",
        "The fork exists for a practical reason — RSSN and the wider Rust ecosystem needed a serialization crate that was still maintained — and it has since grown its own engine on Rust edition 2024: SIMD varint scanning (SSE2 on x86_64, NEON on AArch64), relative-pointer zero-copy (ZeroBuilder, RelativePtr, DeepValidator), bit-level packing, schema fingerprinting and an RFC 8949 CBOR front end.",
        "The format is specified rather than implied. A 64-bit schema fingerprint covers field names, types, order and configuration, so a format change (bincode to CBOR, endianness, integer encoding) produces a different fingerprint instead of silently corrupt data. Existing serde types work out of the box via the serde feature and #[bincode(with_serde)].",
        "The crate is core-only by default (no_std) with opt-in alloc, std, static-size, and async-fiber features, and is verified with Miri, Loom, and property-based tests alongside a dedicated compatibility suite against bincode 1.x and 2.x.",
    ],
    mechanisms: &[
        (
            "Configuration is explicit",
            "There is no implicit default: every encode and decode call takes a Configuration value, so the wire format is a property of the call site rather than of a global.",
        ),
        (
            "Varint layout",
            "Integers below 251 occupy one byte; larger values take a marker byte plus a fixed-width integer. The choice between varint and fixint is part of the configuration, and part of the fingerprint.",
        ),
        (
            "Zero-copy decoding",
            "A relative pointer stores a byte offset instead of an address, so a decoded structure can borrow directly from the input buffer and remain valid after the buffer moves.",
        ),
        (
            "Fingerprint before payload",
            "When enabled, the 64-bit schema hash is written ahead of the payload and checked first, so a mismatched reader fails with a specific error rather than a partial decode.",
        ),
        (
            "Compatibility surface",
            "The 3.x wire format matches bincode 2.x under identical configuration, and config::legacy() reads the 1.x layout for migration.",
        ),
        (
            "no_std layering",
            "The core is core-only; std adds io::Read/Write streaming, and alloc adds the owned containers. Each layer is a feature, not a separate crate.",
        ),
    ],
    architecture: &[
        (
            "src/enc/ & src/de/",
            "Core Encode/Decode traits, bit_writer/bit_reader for sub-byte packing, cbor (RFC 8949), deterministic mode, and async_fiber (UFA).",
        ),
        (
            "src/varint/",
            "SIMD-accelerated varint scanning using SSE2 on x86_64 and NEON on AArch64.",
        ),
        (
            "src/config.rs & src/fingerprint.rs",
            "Explicit Configuration builders (endianness, int encoding, format, limits) and 64-bit schema + config fingerprinting.",
        ),
        (
            "src/features/",
            "Layered feature flags (std, alloc, serde, zero-copy, static-size, bounded) keeping core no_std-compatible.",
        ),
        (
            "derive/ (bincode_derive-next)",
            "Procedural derive macros (Encode, Decode, BorrowDecode, BitPacked, Fingerprint, StaticSize, ZeroCopy) built on virtue-next.",
        ),
        (
            "compatibility/",
            "Cross-version wire compatibility test suite against bincode 1.x and 2.x.",
        ),
    ],
    example: Some(CodeExample {
        title: "rust — bit-packing + fingerprint",
        note: "BitPacked + StaticSize",
        html: "use bincode_next::{config, BitPacked, Fingerprint, StaticSize};\n\n#[derive(BitPacked, StaticSize, Fingerprint, PartialEq, Debug)]\nstruct Telemetry {\n    #[bincode(bits = 1)] is_active: bool,\n    #[bincode(bits = 1)] has_error: bool,\n    #[bincode(bits = 3)] mode: u8,\n}\n\nlet cfg = config::standard().with_bit_packing().with_fingerprint();\nlet t = Telemetry { is_active: true, has_error: false, mode: 5 };\nlet bytes = bincode_next::encode_to_vec(&amp;t, cfg)?;\nlet (decoded, _): (Telemetry, usize) = bincode_next::decode_from_slice(&amp;bytes, cfg)?;\nassert_eq!(decoded, t);",
        plain: "use bincode_next::{config, BitPacked, Fingerprint, StaticSize};\n\n#[derive(BitPacked, StaticSize, Fingerprint, PartialEq, Debug)]\nstruct Telemetry {\n    #[bincode(bits = 1)] is_active: bool,\n    #[bincode(bits = 1)] has_error: bool,\n    #[bincode(bits = 3)] mode: u8,\n}\n\nlet cfg = config::standard().with_bit_packing().with_fingerprint();\nlet t = Telemetry { is_active: true, has_error: false, mode: 5 };\nlet bytes = bincode_next::encode_to_vec(&t, cfg)?;\nlet (decoded, _): (Telemetry, usize) = bincode_next::decode_from_slice(&bytes, cfg)?;\nassert_eq!(decoded, t);",
        caption: "Consecutive #[bincode(bits = N)] fields pack into 1 byte on the wire, while with_fingerprint() prefixes a 64-bit schema and configuration hash.",
    }),
    table: Some(DataTable {
        title: "Format at a glance",
        note: "specification",
        caption: "From the crate documentation and docs/spec.md. “Feature” entries are Cargo features; “config” entries are Configuration methods.",
        headers: ["Capability", "Enabled by", "What it buys"],
        rows: &[
            ("Zero-copy borrow", "feature: zero-copy", "decode &str, &[u8] and nested structs without allocating"),
            ("Bit packing", "config: with_bit_packing()", "sub-byte fields, with PACKED_MAX_SIZE as the bound"),
            ("Static bound", "feature: static-size", "worst-case encoded size known at compile time"),
            ("Fingerprint", "config: with_fingerprint()", "64-bit schema hash covering format and configuration"),
            ("CBOR", "config: with_cbor_format()", "RFC 8949 encoding with deterministic modes"),
            ("Async", "feature: async-fiber", "zero-cost async decoding via UFA"),
            ("Serde bridge", "feature: serde", "Encode/Decode for types that derive serde traits"),
        ],
    }),
    figures: &[],
    install_title: "toml — Cargo.toml",
    install_html: "[dependencies]\n<span class=\"k\">bincode-next</span> = { version = <span class=\"s\">\"{v}\"</span>, features = [<span class=\"s\">\"zero-copy\"</span>] }",
    install_plain: "[dependencies]\nbincode-next = { version = \"{v}\", features = [\"zero-copy\"] }",
    install_note: "The crate is no_std compatible; zero-copy and bit packing are opt-in. Migration notes from 1.x and 2.x are in docs/migration_guide.md.",
    links: &[
        ("crates.io", "bincode-next", "https://crates.io/crates/bincode-next"),
        ("docs.rs", "API reference", "https://docs.rs/bincode-next"),
        ("Benchmarks", "serialization suite", "https://benchmark.apich.org/serialization/"),
        ("Specification", "wire format", "https://github.com/Apich-Organization/bincode/blob/main/docs/spec.md"),
        ("Migration guide", "from 1.x / 2.x", "https://github.com/Apich-Organization/bincode/blob/main/docs/migration_guide.md"),
        ("DOI", "10.6084/m9.figshare.31410402", "https://doi.org/10.6084/m9.figshare.31410402"),
        ("This Week in Rust", "issue 640", "https://this-week-in-rust.org/blog/2026/02/25/this-week-in-rust-640/"),
        ("OpenSSF Best Practices", "project 12960", "https://www.bestpractices.dev/projects/12960"),
    ],
    platform_note: "no_std · x86_64 · AArch64",
    art_note: "zero-fluff binary",
};

static RSSN: ProjectDetail = ProjectDetail {
    intro: &[
        "rssn is a scientific computing library for Rust built around one idea: every symbolic operation is an identity transformation. Differentiating, integrating, solving and simplifying are all requests — diff(f, x), solve(eq, x) — rewritten by rule sets on a slotted e-graph DAG until an equal closed form, or a numeric witness, is extracted.",
        "A shared judgment checker connects the slotted e-graph, proposition graph, and proof DAG: sessions verify scoped theorems, polynomial signs, sum-of-squares certificates, and Fubini/Tonelli integral interchange, while every scalar term carries an inferred dimension with exact rational or symbolic exponents.",
        "Closed forms compile to an SSA tape with reverse gradients and interval enclosures, to Cranelift machine code (jit), or across rows on portable SIMD CPU kernels (x86_64 AVX2/AVX-512, AArch64 NEON, and runtime-dispatched RISC-V V) and wgpu devices (f32 and double-single f64). Arbitrary-precision interval arithmetic in kernels::mp scales up to ~9,800 decimal digits.",
        "For scientific workflows and embedding, rssn ships a 6,373-operator deterministic Kernel Manifest, round-trippable text/LaTeX/Typst/.npy/Parquet/HDF5/NetCDF I/O, dynamic plugins (plugin-cdylib), C/C++ headers (rssn.h, rssn.hpp), and bindings for Python (PyPI), Julia (Artifacts), and R.",
    ],
    mechanisms: &[
        (
            "Rule scheduling",
            "Rewriting runs in tiers — reduce, normalise, explore — so cheap identities settle before expensive searches start, and the fixpoint terminates without unbounded exploration.",
        ),
        (
            "Extraction by target",
            "The engine keeps every equivalent form and picks one at the end: the most compact closed form for symbolic work, or the numerically stable variant for a requested tolerance.",
        ),
        (
            "Kernel manifest",
            "Every operator has a deterministic, self-describing manifest entry — signature, unit, constants — which is what plugins, the C ABI and the bincode-next wire format are built on.",
        ),
        (
            "Compilation backends",
            "Closed forms lower to an SSA tape (gradients, Hessian-vector products, interval enclosures) or to Cranelift machine code with caching and tiered compilation.",
        ),
        (
            "Host callbacks",
            "Checked callback signatures for quadrature, Brent, non-linear least squares and four ODE integrators, including dimensions and error propagation across the ABI.",
        ),
        (
            "Simulation layer",
            "Time-stepping and discretised fields live outside the identity engine: FDM, FEM, FVM, BEM, CFD, molecular dynamics, SPH, spectral and multigrid solvers with ready-made scenarios.",
        ),
    ],
    architecture: &[
        (
            "src/graph/",
            "Domain-free e-graph engine: hash-consed DAG, union-find e-classes, open operator registry, tiered scheduler (Reduce → Normalize → Explore), and graph::dim.",
        ),
        (
            "src/rules/",
            "Modular mathematical rule sets: calculus, algebra, Gröbner/CAD, ODE/PDE, holonomic, Lie/geometric algebra, physics/QFT, discrete math, and numeric operators.",
        ),
        (
            "src/kernels/",
            "Plain numerical algorithms on f64/ndarray: quadrature, stiff ODE/SDE/PDE, dense/sparse/Krylov linalg, FFT/wavelets, convex/MILP, MCMC, meshgen, and kernels::mp.",
        ),
        (
            "src/backend/",
            "SSA tape IR with reverse autodiff & intervals, Cranelift JIT (jit), typed LIR, and backend::device (wgpu with f32 and double-single f64 + launch fusion).",
        ),
        (
            "src/sim/",
            "Time-stepping and field solvers outside the identity engine: FDM, FEM, FVM, BEM, CFD, molecular dynamics, SPH, spectral, multigrid, and sim::scenario::run.",
        ),
        (
            "src/io/ & src/dim/",
            "Text/LaTeX/Typst/plot I/O, .npy, DataFrame, Parquet, HDF5, NetCDF, plus CODATA constants and SI/natural/Planck unit systems.",
        ),
        (
            "src/kernel/ & src/ffi/ & tools/rssn-api-gen/",
            "Deterministic Kernel Manifest, dynamic Value ABI, plugin-cdylib, C/C++ headers (rssn.h/rssn.hpp), and generated Python/Julia/R bindings.",
        ),
    ],
    example: Some(CodeExample {
        title: "rust — Session::compute",
        note: "symbolic + numeric",
        html: "use rssn::api::*;\n\nlet s = Session::new();\nlet x = s.sym(<span class=\"s\">\"x\"</span>);\n\n<span class=\"c\">// Symbolic phase: a closed form</span>\nlet d = s.compute(diff(sin(x) * cos(x), x), &amp;Config::new())?;\nassert_eq!(d.term.to_string(), <span class=\"s\">\"cos(2*x)\"</span>);\n\n<span class=\"c\">// Numeric phase: evaluated at x = 0.0</span>\nlet n = s.compute(\n    diff(sin(x) * cos(x), x),\n    &amp;Config::new().numeric(1e-12).bind(<span class=\"s\">\"x\"</span>, 0.0),\n)?;\nassert_eq!(n.value, Some(1.0));",
        plain: "use rssn::api::*;\n\nlet s = Session::new();\nlet x = s.sym(\"x\");\n\n// Symbolic phase: a closed form\nlet d = s.compute(diff(sin(x) * cos(x), x), &Config::new())?;\nassert_eq!(d.term.to_string(), \"cos(2*x)\");\n\n// Numeric phase: evaluated at x = 0.0\nlet n = s.compute(\n    diff(sin(x) * cos(x), x),\n    &Config::new().numeric(1e-12).bind(\"x\", 0.0),\n)?;\nassert_eq!(n.value, Some(1.0));",
        caption: "The same expression graph serves both Target::Symbolic closed-form extraction and Target::Numeric evaluation with bound parameters.",
    }),
    table: Some(DataTable {
        title: "Coverage at a glance",
        note: "from docs/NUMERICS.md & docs/SYMBOLIC_REASONING.md",
        caption: "A summary of the domains the rule sets and kernels cover. The full operator list, including boundary behaviour, is in the documentation.",
        headers: ["Domain", "Representative capability", "Notes"],
        rows: &[
            ("Calculus", "derivatives, Risch–Trager–Bronstein integration, limits, series", "Hermite reduction + moving endpoints"),
            ("Algebra", "factorisation, Gröbner bases (F4/F5), CAD quantifier elimination", "direct F4 stats + sparse FGLM"),
            ("Differential equations", "ODE classification and solution, PDE on boxes and shells", "Dirichlet, Neumann, Robin, periodic"),
            ("Numerics", "hp-adaptive quadrature, homotopy tubes, TT-cross, Krylov recycling", "NEON + RVV + AVX2/AVX-512 kernels"),
            ("Reasoning", "ProofContext, scoped theorems, polynomial signs, SOS certificates", "Fubini/Tonelli interchange checks"),
            ("Output", "text, LaTeX, Typst, Unicode, plots, .npy, Parquet, HDF5, NetCDF", "round-trippable"),
        ],
    }),
    figures: &[],
    install_title: "shell — cargo",
    install_html: "<span class=\"c\"># the library</span>\ncargo add rssn\n\n<span class=\"c\"># optional: JIT compilation of closed forms</span>\ncargo add rssn --features jit",
    install_plain: "cargo add rssn\ncargo add rssn --features jit",
    install_note: "A C and C++ interface is generated with cbindgen (rssn.h, rssn.hpp) and built with scripts/build_ffi.sh. GPU execution is available behind the gpu-wgpu feature.",
    links: &[
        ("crates.io", "rssn", "https://crates.io/crates/rssn"),
        ("PyPI", "pip install rssn", "https://pypi.org/project/rssn/"),
        ("docs.rs", "API reference", "https://docs.rs/rssn"),
        ("Architecture", "ARCHITECTURE.md", "https://github.com/Apich-Organization/rssn/blob/main/ARCHITECTURE.md"),
        ("Numerical coverage", "NUMERICS.md", "https://github.com/Apich-Organization/rssn/blob/main/docs/NUMERICS.md"),
        ("Symbolic reasoning", "SYMBOLIC_REASONING.md", "https://github.com/Apich-Organization/rssn/blob/main/docs/SYMBOLIC_REASONING.md"),
        ("Backends", "execution model", "https://github.com/Apich-Organization/rssn/blob/main/docs/BACKENDS.md"),
        ("DOI", "10.6084/m9.figshare.31044715", "https://doi.org/10.6084/m9.figshare.31044715"),
        ("System Preprint DOI", "10.5281/zenodo.24939442", "https://doi.org/10.5281/zenodo.24939442"),
        ("This Week in Rust", "issue 653", "https://this-week-in-rust.org/blog/2026/05/27/this-week-in-rust-653/"),
    ],
    platform_note: "Linux · macOS · Windows · wgpu",
    art_note: "symbolic · numeric · compiled",
};

static CARGO_SLIDE: ProjectDetail = ProjectDetail {
    intro: &[
        "cargo-slide is a presentation engine for people who would rather write a deck than lay one out. Slides are Typst markup; playback is a native Rust runtime on tiny-skia, so there is no browser engine, no Electron and no 60 MB of JavaScript between you and the next slide.",
        "A deck can leave the machine in three shapes: a self-contained single executable (~14–15 MB) that runs anywhere, a compressed .slide archive (~1 MB, LZMA2) that plays in slide-viewer, or a pure-Rust Leptos WebAssembly CSR bundle with zero inline JavaScript.",
        "The multi-window desktop editor (slide-editor) renders vector slides directly in the document flow, lets you edit Typst inline on the canvas with debounced live recompilation, and includes a categorized insertion bar, outline sidebar, speaker-note pacing engine, and presentation health audit.",
        "During playback, presenters get a 4-brush whiteboard (Pen, Highlighter, Neon, Arrow), laser pointer, audio DSP mixing, 13 built-in transitions, an interactive SQL/DSL HUD Data Inspector for live CSV/JSON/SQLite charts, and defense-in-depth deck encryption supporting YubiKey PIV tokens, BIP-39 mnemonics, zero-disk RAM unpacking, and ephemeral zeroization.",
    ],
    mechanisms: &[
        (
            "Compile, then blit",
            "Typst produces SVG, usvg normalises it, and tiny-skia rasterises the result into the window. Playback is a tight loop over prepared pages, which is where the 60 FPS comes from.",
        ),
        (
            "Archive format",
            "A .slide file is an LZMA2 archive of the compiled deck plus its assets: about a megabyte for a typical talk, playable without a toolchain.",
        ),
        (
            "WASM target",
            "The same runtime compiles to WebAssembly for online talks and embedding, producing a static bundle with no inline JavaScript.",
        ),
        (
            "SQL-backed charts",
            "Charts are queried from a data source at build or play time, so a deck can show live numbers instead of a screenshot.",
        ),
        (
            "Animation as a trait",
            "Transitions and shader-like effects are implemented as traits, so custom motion lives in Rust next to the deck rather than in a GUI.",
        ),
        (
            "Encrypted decks",
            "A PIV token or a software key pair wraps the deck; the archive is decrypted into memory and the key material is zeroized afterwards.",
        ),
    ],
    architecture: &[
        (
            "crates/slide-core/",
            "Shared deck model (SlideDeck, Slide, Hotspot, StepFragment), Typst/SVG compilation pipeline, SQL/DSL chart engine, and cryptographic envelope + zeroization.",
        ),
        (
            "crates/slide-player/",
            "Native 60 FPS tiny-skia / minifb runtime, 13 transitions, 4-brush whiteboard, laser pointer, HUD Data Inspector, audio DSP (rodio), and anti-dump/anti-debug guards.",
        ),
        (
            "crates/slide-theme/",
            "Built-in slide themes, palettes, aspect ratios, and Typst macro helpers (slide.typ, theme.typ).",
        ),
        (
            "crates/cargo-slide/",
            "Cargo subcommand CLI (init, edit, run, dev, check, build, pack, export, serve, cross) with built-in cross-compilation.",
        ),
        (
            "crates/slide-viewer/",
            "Universal desktop viewer for .slide, .typ, and deck.json files with OS file-association installer (Linux .desktop, macOS .app, Windows Registry).",
        ),
        (
            "crates/slide-editor/",
            "Multi-window WYSIWYG desktop editor with inline Typst editing, categorized insertion bar, outline sidebar, pacing engine, health audit, and GUI encryption.",
        ),
        (
            "crates/slide-web/",
            "Pure-Rust Leptos WebAssembly CSR player with client-side decryption and TTL sessionStorage tokens.",
        ),
    ],
    example: Some(CodeExample {
        title: "typst — slides.typ",
        note: "SQL-backed chart",
        html: "#chart(\n  data: <span class=\"s\">\"assets/telemetry.db\"</span>,\n  sql: <span class=\"s\">\"SELECT service, p99_latency FROM traces WHERE p99_latency &gt; 50 ORDER BY p99_latency DESC\"</span>,\n  type: <span class=\"s\">\"bar\"</span>,\n  title: <span class=\"s\">\"High-Latency Microservices\"</span>\n)",
        plain: "#chart(\n  data: \"assets/telemetry.db\",\n  sql: \"SELECT service, p99_latency FROM traces WHERE p99_latency > 50 ORDER BY p99_latency DESC\",\n  type: \"bar\",\n  title: \"High-Latency Microservices\"\n)",
        caption: "Query CSV, JSON, or SQLite datasets directly from Typst markup; clicking the rendered chart during playback opens the interactive HUD Data Inspector.",
    }),
    table: Some(DataTable {
        title: "Three deliverables",
        note: "delivery formats",
        caption: "From the project README. Sizes are the project's own figures for a typical deck; runtime dependencies are what the audience machine needs.",
        headers: ["Format", "Size", "Runtime requirement"],
        rows: &[
            ("Standalone binary", "~14–15 MB", "none — fully self-contained"),
            (".slide archive", "~1 MB", "slide-viewer"),
            ("WebAssembly bundle", "static HTML + WASM", "any modern browser"),
        ],
    }),
    figures: &[],
    install_title: "shell — cargo",
    install_html: "<span class=\"c\"># install the CLI and editor</span>\ncargo install cargo-slide\n\n<span class=\"c\"># scaffold a five-file project and play it</span>\ncargo slide init talk\ncd talk && cargo slide present",
    install_plain: "cargo install cargo-slide\ncargo slide init talk\ncd talk && cargo slide present",
    install_note: "slide-editor provides the WYSIWYG canvas; slide-viewer plays .slide archives on machines without a toolchain.",
    links: &[
        ("crates.io", "cargo-slide", "https://crates.io/crates/cargo-slide"),
        ("docs.rs", "API reference", "https://docs.rs/cargo-slide"),
        ("Repository", "source + examples", "https://github.com/Apich-Organization/cargo-slide"),
        ("Typst", "typesetting engine", "https://typst.app/"),
        ("tiny-skia", "rendering backend", "https://github.com/RazrFalcon/tiny-skia"),
    ],
    platform_note: "Linux · macOS · Windows · WASM",
    art_note: "typst in · pixels out",
};

static VIRTUE: ProjectDetail = ProjectDetail {
    intro: &[
        "virtue is a helper for writing proc-macro derives. A derive macro is mostly boilerplate: parse the item, walk its fields, emit an impl, and get the generics, where-clauses and lifetimes right. virtue makes that declarative.",
        "You parse the input, get a Generator, and describe the impl you want — functions, arguments, bodies, attributes — through a typed API. The library owns the token plumbing, so a mistake is usually a compile error in your macro rather than a malformed expansion in your user's crate.",
        "Apich maintains virtue-next as a zero-required-dependency foundation for bincode_derive-next and other derive-heavy crates in the organization. proc-macro2 is strictly optional behind a Cargo feature, keeping compile-time overhead near zero while preserving strict semver stability across minor releases.",
    ],
    mechanisms: &[
        (
            "Parse and generate",
            "Parse::new reads the derive input; into_generator hands back a Generator plus the item body to match on.",
        ),
        (
            "Typed builder chain",
            "generate_impl, generate_fn, with_self_arg and body builders replace quote! templates with method calls the compiler can check.",
        ),
        (
            "Attribute handling",
            "Helper attributes are read through the same parse layer, so #[some(attr)] can change what is generated without a second parser.",
        ),
        (
            "Generic plumbing",
            "Generics, where-clauses and lifetimes are copied into the generated impl correctly, including the bounds the trait requires.",
        ),
        (
            "Spanned errors",
            "Errors carry a span, so a bad derive points at the offending token instead of the macro invocation.",
        ),
        (
            "Optional dependency",
            "proc-macro2 is behind a feature: crates that already depend on it enable it, and everyone else pays nothing.",
        ),
    ],
    architecture: &[
        (
            "src/parse/",
            "Token-stream parser for derive inputs: data_type.rs, body.rs (structs & enums), attributes.rs, generics.rs (lifetimes, type params, where-clauses), and visibility.rs.",
        ),
        (
            "src/generate/",
            "Typed code builders: generator.rs, impl.rs, impl_for.rs, gen_struct.rs, gen_enum.rs, generate_item.rs, generate_mod.rs, and stream_builder.rs.",
        ),
        (
            "src/error.rs & src/utils.rs",
            "Spanned Error type converting directly to compile_error! token streams and token utilities.",
        ),
        (
            "test/ & test/derive/",
            "End-to-end proc-macro integration test workspace exercising structs, enums, generics, lifetimes, and helper attributes.",
        ),
    ],
    example: Some(CodeExample {
        title: "rust — proc_macro_derive",
        note: "typed builder",
        html: "use virtue::prelude::*;\n\n#[proc_macro_derive(YourDerive, attributes(some))]\npub fn derive_your(input: TokenStream) -&gt; TokenStream {\n    let parse = match Parse::new(input) {\n        Ok(p) =&gt; p,\n        Err(e) =&gt; return e.into_token_stream(),\n    };\n    let (mut generator, body) = parse.into_generator();\n    if let Body::Struct(_s) = body {\n        let _ = generator\n            .impl_for(<span class=\"s\">\"YourTrait\"</span>)\n            .and_then(|mut imp| {\n                imp.generate_fn(<span class=\"s\">\"your_fn\"</span>)\n                    .with_self_arg(FnSelfArg::RefSelf)\n                    .body(|b| { b.push_parsed(<span class=\"s\">\"println!(\\\"Hello\\\");\"</span>)?; Ok(()) })\n            });\n    }\n    generator.finish().unwrap_or_else(|e| e.into_token_stream())\n}",
        plain: "use virtue::prelude::*;\n\n#[proc_macro_derive(YourDerive, attributes(some))]\npub fn derive_your(input: TokenStream) -> TokenStream {\n    let parse = match Parse::new(input) {\n        Ok(p) => p,\n        Err(e) => return e.into_token_stream(),\n    };\n    let (mut generator, body) = parse.into_generator();\n    if let Body::Struct(_s) = body {\n        let _ = generator\n            .impl_for(\"YourTrait\")\n            .and_then(|mut imp| {\n                imp.generate_fn(\"your_fn\")\n                    .with_self_arg(FnSelfArg::RefSelf)\n                    .body(|b| { b.push_parsed(\"println!(\\\"Hello\\\");\")?; Ok(()) })\n            });\n    }\n    generator.finish().unwrap_or_else(|e| e.into_token_stream())\n}",
        caption: "Parse::new validates the item and generics once; Generator::impl_for emits the trait impl with lifetimes and where-clauses preserved.",
    }),
    table: Some(DataTable {
        title: "Core API surface",
        note: "virtue::prelude",
        caption: "Primary types exposed by virtue-next for parsing derive inputs and emitting trait implementations.",
        headers: ["Type / Feature", "Role", "Notes"],
        rows: &[
            ("Parse::new", "Parses struct or enum TokenStream", "Extracts generics, lifetimes, visibility, and attributes"),
            ("Body::Struct / Enum", "Matches struct fields and enum variants", "Handles Fields::Tuple, Fields::Struct, Fields::Unit"),
            ("Generator::impl_for", "Starts an impl Trait for Type block", "Copies generic parameters and where-clauses automatically"),
            ("FnBuilder", "Declares fn signature, args, and body", "Supports self, &self, &mut self, and custom receivers"),
            ("StreamBuilder", "Typed token stream accumulator", "Replaces quote! with checked token construction"),
            ("GenerateMod / GenStruct", "Emits helper modules and nested items", "Supports visibility, attributes, and doc comments"),
            ("Error", "Spanned macro diagnostic", "Converts directly to compile_error! via into_token_stream()"),
            ("feature: proc-macro2", "Optional proc-macro2 bridge", "Off by default for zero required dependencies"),
        ],
    }),
    figures: &[],
    install_title: "toml — Cargo.toml",
    install_html: "[lib]\nproc-macro = <span class=\"k\">true</span>\n\n[dependencies]\n<span class=\"k\">virtue-next</span> = <span class=\"s\">\"{v}\"</span>",
    install_plain: "[lib]\nproc-macro = true\n\n[dependencies]\nvirtue-next = \"{v}\"",
    install_note: "The crate is published as virtue-next. It is used by bincode-next's derive crate and by other derive-heavy crates in the organization.",
    links: &[
        ("crates.io", "virtue-next", "https://crates.io/crates/virtue-next"),
        ("docs.rs", "API reference", "https://docs.rs/virtue-next"),
        ("Repository", "source + tests", "https://github.com/Apich-Organization/virtue"),
    ],
    platform_note: "proc-macro · stable Rust",
    art_note: "declarative derives",
};

static AEVIA: ProjectDetail = ProjectDetail {
    intro: &[
        "Aevia is a functional language for scientific computing whose type system knows about physical dimensions. An expression such as 3 m + 2 s is rejected before the program runs, because metres and seconds do not add — and the compiler reports the mismatch at the point of the mistake. The standard prelude pairs persistent Map<k, v> and Set<a> with units, affine points, and scoped assuming/@theorem/@contract verification.",
        "The language is implemented across two Cargo workspaces plus the sibling RSSN repository: a 15-crate Language Workspace (lexer, parser, dimension unifier, Core IR, 41 standard library modules, formatter, linter, doc builder, LSP, and DAP debugger) and a 6-crate Platform Workspace (aevia-pkg, PostgreSQL registry server, and Leptos SSR web frontend) that never links the numerical engine.",
        "Checked modules cache interfaces on disk in the .aevi v4 format using bincode-next 3.2 and an FNV-1a checksum. Execution lowers typed ASTs to Administrative Normal Form (ANF) Core IR with explicit closure conversion and trampolined tail calls, compiling hot pure scalar functions to Cranelift machine code (@jit), offloading dense Float maps to wgpu, and scaling across Rayon worker replicas.",
        "The toolchain ships as aevia, aevia-lsp, and aevia-pkg, with an installer that verifies a SHA-256 checksum and the GitHub release attestation before placing binaries on PATH. The interactive book, standard-library reference, and language specification live alongside the registry at aevia.apich.org.",
    ],
    mechanisms: &[
        (
            "The check pipeline",
            "Source is parsed, names resolved, then types and dimensions are checked together: a unit is part of the type, so a dimensional error is reported by the same pass that reports a type error.",
        ),
        (
            "Lowering to Core IR",
            "Checked code becomes a small core language that the interpreter runs with typed operator dispatch and tail calls — the surface syntax never reaches the evaluator.",
        ),
        (
            "Module cache",
            "Checked interfaces are cached with bincode-next and a schema fingerprint; an incompatible cache entry is rebuilt rather than misread.",
        ),
        (
            "Package registry",
            "aevia-pkg resolves dependencies, writes a lockfile, and publishes signed packages: a short-lived publish statement binds name, version and digest, and its nonce is single-use.",
        ),
        (
            "Documentation without execution",
            "The documentation builder parses source as data and never runs package code, so a published page cannot execute anything on the reader's machine.",
        ),
        (
            "Sandboxed tutorials",
            "The optional tutorial runner executes examples in a rootless container with no network and no host mounts.",
        ),
    ],
    architecture: &[
        (
            "crates/aevia-dim & aevia-syntax & aevia-types",
            "Lexer/parser, physical dimension algebra (DimUnifier), row/shape typing, and RSSN overload resolution (OpKey).",
        ),
        (
            "crates/aevia-ir & aevia-core",
            "ANF lowering, closure conversion, BooleanFacts dead-branch pass, .aevi v4 disk cache, slot-frame IR evaluator, Cranelift @jit, wgpu offload, Rayon parallel replicas, and DAP debugger.",
        ),
        (
            "crates/aevia-rssn & aevia-std",
            "RSSN Kernel Manifest bridge (BLAKE3 hash) and 41 standard library modules (linalg, ode, pde, sde, fft, stats, special, sim, npy, etc.).",
        ),
        (
            "crates/aevia-analysis & aevia-lsp",
            "Protocol-agnostic semantic analysis (AnalysisCache, cursor index, actions) and JSON-RPC stdio language server.",
        ),
        (
            "crates/aevia-fmt & aevia-doc & aevia-lint & aevia-cli",
            "Formatter, non-executing doc builder, linter (@allow/@warn/@deny/@forbid), and the aevia CLI/REPL.",
        ),
        (
            "platform/ (6 crates)",
            "Separate Cargo workspace for aevia-pkg (signed publishing & lockfiles), aevia-registry-server, PostgreSQL store, Leptos SSR frontend, and doc renderer.",
        ),
    ],
    example: Some(CodeExample {
        title: "aevia — examples/kinematics.aev",
        note: "dimensional types",
        html: "module Kinematics\n\nlet g = 9.80665 m/s^2\n\nfn fall_time(h: Real[L]): Real[T] = sqrt(2 * h / g)\n\nfn main(): IO Unit = do\n    let h = 20.0 m\n    println(<span class=\"s\">\"fall time from {h} = {fall_time(h)}\"</span>)\n    match approx(fall_time(h)) with\n    | Ok(t) -&gt; println(<span class=\"s\">\"numerically       = {t}\"</span>)\n    | Err(e) -&gt; println(<span class=\"s\">\"approx failed: {e}\"</span>)",
        plain: "module Kinematics\n\nlet g = 9.80665 m/s^2\n\nfn fall_time(h: Real[L]): Real[T] = sqrt(2 * h / g)\n\nfn main(): IO Unit = do\n    let h = 20.0 m\n    println(\"fall time from {h} = {fall_time(h)}\")\n    match approx(fall_time(h)) with\n    | Ok(t) -> println(\"numerically       = {t}\")\n    | Err(e) -> println(\"approx failed: {e}\")",
        caption: "fall_time requires a length Real[L] and returns a time Real[T]; sqrt(2 * h / g) stays exact symbolically until approx converts it to a float.",
    }),
    table: Some(DataTable {
        title: "Toolchain & commands",
        note: "aevia · aevia-lsp · aevia-pkg",
        caption: "Core binaries and subcommands shipped with the Aevia toolchain.",
        headers: ["Command / Binary", "Purpose", "Notes"],
        rows: &[
            ("aevia check / run / test", "Type- and dimension-check, execute, or run tests", "Drives aevia-core/src/driver.rs"),
            ("aevia (REPL)", "Interactive prompt with :type and :rssn-backend", "Inspects symbolic forms and dimensions live"),
            ("aevia fmt / doc / lint", "Format, build static docs, and lint modules", "doc parses source as data without executing"),
            ("aevia devices / toolchain", "Inspect SIMD/wgpu devices and manage channels", "Supports stable and nightly channels"),
            ("aevia-lsp & aevia dap", "IDE language server and debug adapter", "Diagnostics, navigation, and breakpoints"),
            ("aevia-pkg", "Package manager and registry client", "aevia.toml manifests, lockfiles, signed publishing"),
        ],
    }),
    figures: &[],
    install_title: "shell — install",
    install_html: "<span class=\"c\"># verify, then install the toolchain</span>\ncurl -fsSL https://aevia.apich.org/install.sh | sh\n\n<span class=\"c\"># check a model and run it</span>\naevia check examples/kinematics.aev\naevia run examples/kinematics.aev",
    install_plain: "curl -fsSL https://aevia.apich.org/install.sh | sh\naevia check examples/kinematics.aev\naevia run examples/kinematics.aev",
    install_note: "The platform — registry, book, standard library and playground — lives at aevia.apich.org. The installer requires the GitHub CLI with release attestation support.",
    links: &[
        ("aevia.apich.org", "platform + docs", "https://aevia.apich.org/"),
        ("The Aevia Book", "interactive edition", "https://aevia.apich.org/book?lang=en"),
        ("Standard library", "reference", "https://aevia.apich.org/stdlib?lang=en"),
        ("Language specification", "single page", "https://github.com/Apich-Organization/aevia/blob/main/Aevia-Language-Specification.en.html"),
        ("Repository", "source + examples", "https://github.com/Apich-Organization/aevia"),
        ("DOI", "10.6084/m9.figshare.35156686", "https://doi.org/10.6084/m9.figshare.35156686"),
        ("System Preprint DOI", "10.5281/zenodo.24939442", "https://doi.org/10.5281/zenodo.24939442"),
        ("llms.txt", "for text clients", "https://aevia.apich.org/llms.txt"),
    ],
    platform_note: "Linux · macOS · Windows",
    art_note: "3 m + 2 s is a type error",
};
