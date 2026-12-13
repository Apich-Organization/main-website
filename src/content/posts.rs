//! Blog posts. Bodies are stored as HTML fragments so the server render and the
//! hydrated client render are byte-identical and no markdown parser ships to
//! the browser.

#[derive(Clone, Copy)]
pub struct Post {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    /// Human-readable date, e.g. "20 June 2026".
    pub date: &'static str,
    /// RFC 822 date for the RSS feed.
    pub rfc822: &'static str,
    /// ISO date for structured data and the sitemap.
    pub iso: &'static str,
    pub reading_time: &'static str,
    pub tag: &'static str,
    pub body: &'static str,
}

pub static ALL: &[Post] = &[
    DECEMBER_2026_UPDATES,
    RSSN_AEVIA_RELEASE,
    SPONSORSHIPS,
    HELLO,
];

static DECEMBER_2026_UPDATES: Post = Post {
    slug: "releasing-rssn-0-3-1-aevia-0-1-1-dtact-0-4-0",
    title: "Releasing RSSN v0.3.1, Aevia v0.1.1, Dtact v0.4.0, and Ensia v0.2.1",
    summary: "RSSN v0.3.1 brings a unified proof/judgment checker, AArch64 NEON and RISC-V V kernels, and a 6,373-operator manifest; Aevia v0.1.1 adds Map<k, v>, @theorem/@contract verification, and offline manuals; Dtact v0.4.0 adds LoongArch support; Ensia v0.2.1 updates AArch64 and support tiers.",
    date: "13 December 2026",
    rfc822: "Sun, 13 Dec 2026 10:45:00 +0000",
    iso: "2026-12-13",
    reading_time: "5 min read",
    tag: "Release",
    body: r#"
<p>We shipped a coordinated set of December releases across our core projects today: <a href="/projects/rssn/">RSSN v0.3.1</a>, <a href="/projects/aevia/">Aevia v0.1.1</a>, <a href="/projects/dtact/">Dtact v0.4.0</a>, and <a href="/projects/ensia/">Ensia v0.2.1</a>.</p>

<h2>RSSN v0.3.1</h2>
<p>RSSN v0.3.1 expands both symbolic reasoning and portable numerical execution:</p>
<ul>
  <li><strong>Unified judgment checker</strong>: <code>ProofContext</code> and <code>assuming</code> connect the slotted e-graph, proposition graph, and proof DAG to verify scoped theorems, polynomial signs, sum-of-squares certificates, and Fubini/Tonelli integral interchange.</li>
  <li><strong>Algebra and calculus</strong>: Risch–Trager–Bronstein integration covers mixed differential towers, algebraic curves, and moving-endpoint parameter integrals; direct F4 Gröbner runs expose matrix and pair statistics via <code>f4_basis_with_stats_in</code>.</li>
  <li><strong>Portable SIMD &amp; numerics</strong>: AArch64 NEON and RISC-V V (with runtime RV64GC dispatch) now accelerate time stepping, particle updates, and stencils, alongside certified complex root clusters, homotopy tubes, adaptive TT-cross, and complex <code>eval_term</code>.</li>
  <li><strong>Bindings &amp; manifest</strong>: The deterministic kernel manifest now covers 6,373 operators, all four SDKs (Python on PyPI, Julia with populated <code>Artifacts.toml</code>, R, and C++) share 82 conformance cases, and third-party notices are verified in CI.</li>
</ul>

<h2>Aevia v0.1.1</h2>
<p>Built on RSSN 0.3.1, Aevia v0.1.1 strengthens static verification, data structures, and offline documentation:</p>
<ul>
  <li><strong>Language &amp; reasoning</strong>: Persistent ordered <code>Map&lt;k, v&gt;</code> joins <code>Set&lt;a&gt;</code> in the Prelude; scoped <code>assuming</code> blocks, <code>Prop</code>, <code>@predicate</code>, <code>@theorem</code>, and callable <code>@contract</code> conditions share a proof context across the AST interpreter and Core IR.</li>
  <li><strong>Units &amp; numerics</strong>: Contextual inches (<code>in</code>), <code>%</code>, IEC bit/byte prefixes, exact rational affine temperature conversions, symbolic &pi; angle conversions, and general positive p-norms.</li>
  <li><strong>Offline manuals &amp; editors</strong>: The bilingual book, architecture manual, and language specification render Mermaid diagrams completely offline; <code>aevia doc</code> builds standalone HTML indexes for local and cached packages; VS Code, JetBrains, Zed, Emacs, and Tree-sitter packages are updated to 0.1.1.</li>
</ul>

<h2>Dtact v0.4.0 and Ensia v0.2.1</h2>
<p><a href="/projects/dtact/">Dtact v0.4.0</a> adds LoongArch runtime support, unifies AArch64 BTI/PAC handling in the assembly context switchers, and includes scheduler performance optimizations. <a href="/projects/ensia/">Ensia v0.2.1</a> ships AArch64 fixes alongside explicit Tier 0/1/2 platform support documentation.</p>
"#,
};

static RSSN_AEVIA_RELEASE: Post = Post {
    slug: "releasing-rssn-0-3-and-aevia-0-1",
    title: "Releasing RSSN v0.3.0 and Aevia v0.1.0",
    summary: "RSSN v0.3.0 and Aevia v0.1.0 are out with an e-graph rewrite engine, portable JIT/device backends, Python/Julia/R/C++ bindings, and updates on bincode-next, dtact, and cargo-slide.",
    date: "1 December 2026",
    rfc822: "Tue, 01 Dec 2026 09:00:00 +0000",
    iso: "2026-12-01",
    reading_time: "7 min read",
    tag: "Release",
    body: r#"
<p>Christmas is coming and 2026 is winding down. We're finally releasing RSSN v0.3.0 and Aevia v0.1.0, which we promised back in February to ship before May. The architecture shift turned out to be harder than we expected, and coordinating with upstream projects and other communities took time too — but anyway, here we are in December.</p>

<p>For those who haven't come across them before: <a href="/projects/rssn/">RSSN</a> is a symbolic and numerical computing engine, and <a href="/projects/aevia/">Aevia</a> is a functional language for scientific computing built on top of it. Both are written in Rust, and this release of RSSN also ships Python, C++, Julia, and R bindings.</p>

<p>This post is more of a starting point for conversation than a deep dive, though deeper discussions are very welcome. As for benchmarks: some of the discussions around our earlier results got pretty unpleasant, so we're leaving our own comparisons out this time and would rather leave benchmarking to independent third parties going forward.</p>

<h2>What's new in RSSN</h2>

<p>RSSN v0.1 and v0.2 used a central enum for symbolic expressions, with numerics kept separate. That's a fairly standard approach, and a solid one. After several months of discussion, though, we decided to take a somewhat more academic direction in v0.3.0.</p>

<p>Symbolic operations are now rewritten into equivalent terms on an e-graph, and a computation can target either a symbolic or a numeric result. For numeric results, the engine can also fall back to approximations provided by kernels when needed. Those may carry an error estimate or an interval ball, depending on the guarantees of the underlying algorithm.</p>

<p>The JIT in v0.2.0 was one of the parts we were least happy with, so we redesigned the execution backend to make it portable while still using Cranelift for JIT compilation. The hardware abstraction layer has two parts: <code>backend::Backend</code> compiles terms into callable functions (optionally through a tape IR), while <code>backend::device::Device</code> manages buffers and compiles and launches kernels. <code>DeviceBackend</code> connects the two.</p>

<p>We also spent time tightening the boundaries between the engine and its bindings. RSSN now has Python, C++, Julia, and R bindings (some requested by other communities), and also powers Aevia. Keeping wrappers and their documentation consistent across all of them isn't the most glamorous problem, but it does take careful design. The bindings share a C ABI, and a kernel manifest describes operators, signatures, and capabilities. Persistent <code>OpKey</code>s identify overloads across builds as long as their rule set, name, and signature stay the same.</p>

<p>OK, this is a post rather than a full architecture doc. For the full picture, see <a href="https://aevia.apich.org/architecture" target="_blank" rel="noopener noreferrer">Aevia's architecture documentation</a> and the <a href="https://docs.apich.org/projects/rssn" target="_blank" rel="noopener noreferrer">RSSN docs</a>. (PS: I think the architecture doc is still a bit too dense, so maybe I'll write a personal blog post about it later.)</p>

<h2>RSSN examples</h2>

<p>RSSN v0.3.0 is a major breaking release, so here are a few examples of the new APIs across languages.</p>

<h3>Rust</h3>

<pre><code>use rssn::api::*;

fn main() -&gt; Result&lt;(), ComputeError&gt; {
    let s = Session::new();
    let x = s.sym("x");
    let request = diff(sin(x) * cos(x), x);

    let formula = s.compute(request, &amp;Config::new())?;
    assert_eq!(formula.term.to_string(), "cos(2*x)");

    let at_zero = Config::new().numeric(1e-12).bind("x", 0.0);
    assert_eq!(s.compute(request, &amp;at_zero)?.value, Some(1.0));
    Ok(())
}</code></pre>

<h3>Python</h3>

<p>This is the first release of the Python bindings, and we're not sure how natural the API will feel to Python users yet. We'd especially appreciate feedback here, since we're not primarily Python developers and may have brought some Rust habits along with us.</p>

<p>RSSN is on PyPI, so you can install it with:</p>

<pre><code>pip install rssn</code></pre>

<p>For symbolic computations:</p>

<pre><code>import rssn

s = rssn.Session()
x = s.sym("x")

t = rssn.diff(rssn.sin(x) * rssn.cos(x), x)   # a request, not a result
str(t)                                        # 'diff(cos(x)*sin(x), x)'
s.compute(t).text                             # 'cos(2*x)'

s.compute(rssn.integral(x**2, x)).text        # '1/3*x^3'
s.compute("defint(x^2, x, 0, 1)").text        # '1/3'
s.compute("taylor(sin(x), x, 0, 5)").text     # 'x - 1/6*x^3 + 1/120*x^5'
s.compute("limit(sin(x)/x, x, 0)").text       # '1'
s.compute("sum(1/(k*(k+1)), k, 1, n)").text   # '1 - 1/(n + 1)'
s.simplify("(x^2 - 1)/(x - 1)").text          # 'x + 1'</code></pre>

<p>And for a numeric result, continuing with the same session and <code>x</code>:</p>

<pre><code>cfg = rssn.Config().numeric(1e-12).bind("x", 0.5)
answer = s.compute(rssn.diff(rssn.sin(x), x), cfg)
answer.value          # 0.877582561890373
answer.error          # the estimated absolute error

s.eval("sin(x) + 1", {"x": 0.0})     # evaluation without running any rule</code></pre>

<p>In particular, we'd love to hear your thoughts on the request/compute distinction, the result objects, and the mix of Python expressions and string input. Does this feel reasonable, or does it make you want to reach for a different API?</p>

<h3>Julia</h3>

<p>This is also the first release of the Julia bindings, and we'd appreciate feedback on the API for the same reason — we're not primarily Julia developers and may have carried over some Rust habits.</p>

<p>We know Julia and SciML already have <a href="https://symbolics.juliasymbolics.org/" target="_blank" rel="noopener noreferrer">Symbolics.jl</a>, among other symbolic tools. Our understanding is that Symbolics.jl focuses heavily on symbolic work tied to numerical computing, while RSSN also targets more general computer algebra. We may be missing nuances here, though, and we'd be interested to hear how people in the Julia community see the relationship.</p>

<p>We've applied to add RSSN to the Julia General registry, but it hasn't been approved yet. For now, download the archives from the <a href="https://github.com/Apich-Organization/rssn/releases/tag/v0.3.0" target="_blank" rel="noopener noreferrer">GitHub release</a>. From a directory where <code>bindings/julia</code> points to the unpacked Julia bindings, you can instantiate their environment and set the library path:</p>

<pre><code>julia --project=bindings/julia -e 'using Pkg; Pkg.instantiate()'
export RSSN_LIB=/path/to/library-directory  # a full shared-library path also works</code></pre>

<p>To use the bindings from another Julia environment, you can develop the local package into it instead:</p>

<pre><code>using Pkg
Pkg.develop(path = "bindings/julia")
using RSSN</code></pre>

<p>For symbolic computations, assuming <code>session</code> is an RSSN session:</p>

<pre><code>x = sym(session, "x")

t = diff(sin(x) * cos(x), x)      # a request, not a result
text(t)                           # "diff(cos(x)*sin(x), x)"
compute(t).text                   # "cos(2*x)"

compute(integral(x^2, x)).text                       # "1/3*x^3"
compute(parse_term(session, "defint(x^2, x, 0, 1)")).text
compute(parse_term(session, "taylor(sin(x), x, 0, 5)")).text
compute(parse_term(session, "limit(sin(x)/x, x, 0)")).text
simplify(session, "(x^2 - 1)/(x - 1)").text          # "x + 1"</code></pre>

<p>And for a numeric result:</p>

<pre><code>cfg = bind!(numeric!(Config(), 1e-12), "x", 0.5)
answer = compute(diff(sin(x), x), cfg)
answer.value          # 0.877582561890373
answer.error          # the estimated absolute error

eval_term(parse_term(session, "sin(x) + 1"), Dict("x" =&gt; 0.0))   # 1.0</code></pre>

<p><code>compute_all</code> runs several requests in parallel inside the library:</p>

<pre><code>answers = compute_all(session, ["diff(x^3, x)", "integral(x^2, x)", "gcd(4, 6)"])
compute_all(session, ["1 + 1", "diff(x^2, x)"], config = cfg, errors = :collect)</code></pre>

<p>As with Python, we'd love to hear your thoughts on the request/compute distinction, the result objects, and the mix of Julia expressions and string input. Do the naming and mutating functions (<code>numeric!</code>, <code>bind!</code>) feel idiomatic for a Julia package? And if the installation process or parallel API feels awkward, we'd like to hear about that too.</p>

<h2>Aevia</h2>

<p><a href="/projects/aevia/">Aevia</a> is a different kind of project: it's a functional language for scientific computing. It's written in Rust, with RSSN providing the symbolic and numerical engine, but its design is much more of a programming-language effort. We won't go into the full architecture here to keep this post from getting too long.</p>

<p>Here is a small example, though:</p>

<pre><code>fn energy(x: Real[Length]): Real[Energy] = (2 N/m) * x^2 / 2

test "restoring force at three metres" =
    let gradient = diff(energy)
    approx(-gradient(3 m)) == Ok(-6.0 N)</code></pre>

<p>One of the core ideas is that physical dimensions live in the type system, which we think is especially useful in engineering and physics.</p>

<p>You can install Aevia with:</p>

<pre><code>curl -fsSL 'https://aevia.apich.org/install.sh' | sh</code></pre>

<p>or on Windows (PowerShell):</p>

<pre><code>&amp; ([scriptblock]::Create((irm 'https://aevia.apich.org/install.ps1')))</code></pre>

<h2>Quality and engineering</h2>

<p>It's been 15 months since RSSN started. Looking back, we have to admit that at the beginning we didn't have the engineering experience to build a project of this scope properly, and the code — as well as our communication with the community — was pretty messy. We've grown a lot since then.</p>

<p>RSSN and Aevia are still in their early stages, though, and there are certainly more bugs to find despite our testing matrix. Bug reports and contributions are very welcome.</p>

<p>We use Bazel as our build system, and the CI is fairly heavy because it covers 10 platforms. We're also working on smoothing out the contributor experience, so feedback on that is welcome too.</p>

<p>Finally, thanks to all the contributors (including <code>@jolars</code>, <code>@cn-starlabs</code>, <code>@RheaCherry</code>, and many others) and community members who have contributed code or ideas, and to all the sponsors who have backed us throughout development. Detailed lists can be found on our <a href="/sponsor/#acknowledgments">sponsorship and acknowledgments page</a>.</p>

<h2>Other project updates</h2>

<p><a href="/projects/bincode/">bincode-next</a> v3.2.0 is out, with several security and performance fixes. <a href="/projects/dtact/">dtact</a> v0.3.1 is also out, with fixes to its formal verification model.</p>

<p>We also released <a href="/projects/cargo-slide/">cargo-slide</a>, a presentation tool based on Typst. You can write your slides in Typst and package them into a standalone binary, a compressed <code>.slide</code> archive, or a static WASM bundle.</p>

<p>Here's an example deck:</p>

<pre><code>#import "theme.typ": *

#show: slide-theme.with(aspect-ratio: "16-9", theme: "dark")

#title-slide(
  title: "Building Modern Slides with Rust &amp; Typst",
  subtitle: "Native Binary • LZMA2 Standalone Packages • Zero-JS Leptos CSR • Advanced Brushes",
  author: "Cargo Slide Team",
  date: "2026",
)
#audio("assets/ambient.wav", autoplay: true, loop: true, volume: 0.5)

#slide(title: "Architecture: Typst Functional Markup to Native Engine", transition: "slide-left")[
  #align(center)[#image("assets/architecture.svg", height: 4.4cm)]

  #v(0.2cm)
  #grid(
    columns: (1fr, 1fr, 1fr),
    gutter: 0.8cm,
    callout(title: "Typst Functional Markup", stroke-color: slide-colors.accent)[
      Incremental compilation and vectorized SVG rendering, without a browser.
    ],
    callout(title: "Rust Core Blitter", stroke-color: slide-colors.accent-orange)[
      A tiny-skia 32-bit ARGB software blitter, with no GPU driver dependency and a locked 60 FPS swapchain on all platforms.
    ],
    callout(title: "Multi-Threaded Audio DSP", stroke-color: slide-colors.accent-cyan)[
      A Rodio audio mixing thread with volume fades, loop playback, and a floating volume HUD.
    ]
  )
]

#slide(title: "In-Slide Component Animations &amp; Fragment Builds", transition: "iris")[
  Press *Space* / *Left-Click* to reveal each component sequentially (or *Backspace* / *Right-Click* to step back):

  #v(0.25cm)
  #step(1, effect: "fade-in")[
    #callout(title: "Step 1: Compiler Pipeline (#step(1, effect: 'fade-in'))", stroke-color: slide-colors.accent)[
      Typst source compiles into a vectorized SVG DOM. Hotspots, internal jumps, media queries, and component fragments are indexed automatically.
    ]
  ]

  #v(0.25cm)
  #step(2, effect: "slide-up")[
    #callout(title: "Step 2: Directional Slide-Up (#step(2, effect: 'slide-up'))", stroke-color: slide-colors.accent-cyan)[
      Cubic interpolation moves the component into place while fading it in.
    ]
  ]

  #v(0.25cm)
  #step(3, effect: "glitch")[
    #callout(title: "Step 3: Cyberpunk RGB Glitch (#step(3, effect: 'glitch'))", stroke-color: slide-colors.accent-purple)[
      Scanline jitter and RGB channel separation for a glitch effect, with no overhead.
    ]
  ]
]</code></pre>

<p>You can install the main CLI crate with:</p>

<pre><code>cargo install cargo-slide</code></pre>

<p>There is also a WYSIWYG editor, which you can install with:</p>

<pre><code>cargo install slide-editor</code></pre>

<p>Though the editor is much less well tested than the core crate, and we're still working on improving the experience. Feedback is welcome.</p>

<h2>Links</h2>

<ul>
  <li><a href="/projects/rssn/">RSSN homepage</a> · <a href="https://github.com/Apich-Organization/rssn/" target="_blank" rel="noopener noreferrer">RSSN repo</a></li>
  <li><a href="https://aevia.apich.org/" target="_blank" rel="noopener noreferrer">Aevia homepage</a> · <a href="https://github.com/Apich-Organization/aevia" target="_blank" rel="noopener noreferrer">Aevia repo</a></li>
  <li><a href="https://docs.apich.org/" target="_blank" rel="noopener noreferrer">Documentation hub</a> · <a href="https://forum.apich.org/" target="_blank" rel="noopener noreferrer">Community forum</a></li>
  <li><a href="https://discord.gg/D5e2czMTT9" target="_blank" rel="noopener noreferrer">Discord</a> · <a href="https://apich.zulipchat.com/" target="_blank" rel="noopener noreferrer">Zulip</a></li>
</ul>
"#,
};

static SPONSORSHIPS: Post = Post {
    slug: "sponsorships-moving-to-open-collective",
    title: "Sponsorships are moving to Open Collective",
    summary: "Financial hosting for the organization and for six of our projects now runs through Open Collective, with transparent budgets and per-project collectives.",
    date: "20 June 2026",
    rfc822: "Sat, 20 Jun 2026 09:00:00 +0000",
    iso: "2026-06-20",
    reading_time: "3 min read",
    tag: "Announcement",
    body: r#"
<p>To better support our mission of fostering a transparent and collaborative open-source environment, the Apich Organization has moved its financial hosting to <a href="https://opencollective.com/apich-organization" target="_blank" rel="noopener noreferrer">Open Collective</a>, under the fiscal host <a href="https://opencollective.com/opensource" target="_blank" rel="noopener noreferrer">Open Source Collective</a>.</p>

<h2>What changes</h2>
<p>Every contribution now lands in a public budget. You can see what comes in, what is spent, and which project it supports. Nothing about the projects themselves changes: the licenses stay the same, the repositories stay where they are, and no feature is moved behind a paywall.</p>

<h2>Where to contribute</h2>
<p>The organization collective funds general maintenance, infrastructure, security work and the projects that do not have a dedicated page:</p>
<ul>
  <li><a href="https://opencollective.com/apich-organization" target="_blank" rel="noopener noreferrer">apich-organization</a> — general contributions, infrastructure, and projects without a dedicated collective.</li>
  <li><a href="https://opencollective.com/apich-organization/projects/aevia" target="_blank" rel="noopener noreferrer">aevia</a></li>
  <li><a href="https://opencollective.com/apich-organization/projects/rssn" target="_blank" rel="noopener noreferrer">rssn</a></li>
  <li><a href="https://opencollective.com/apich-organization/projects/cargo-slide" target="_blank" rel="noopener noreferrer">cargo-slide</a></li>
  <li><a href="https://opencollective.com/apich-organization/projects/ensia" target="_blank" rel="noopener noreferrer">ensia</a></li>
  <li><a href="https://opencollective.com/apich-organization/projects/dtact" target="_blank" rel="noopener noreferrer">dtact</a></li>
  <li><a href="https://opencollective.com/apich-organization/projects/bincode-next" target="_blank" rel="noopener noreferrer">bincode-next</a></li>
</ul>

<h2>Tiers</h2>
<p>Project collectives start at $5 per month (Backer) and scale to Sponsor ($50), Enterprise Sponsor ($500) and Project Member ($5,000). The organization collective adds a $25 Donator tier and a $100 Sponsor tier that places your logo on this site.</p>

<h2>What we spend it on</h2>
<p>Compute for continuous integration and benchmarks, code-signing and release infrastructure, security audits, and the maintainers' time. We publish updates on the collective as those costs are incurred.</p>

<p>Thank you to everyone who has contributed code, reviews, bug reports, or money. If your organization depends on our work in production, the <a href="/sponsor/">sponsorship page</a> explains which tier fits.</p>
"#,
};

static HELLO: Post = Post {
    slug: "hello-apich",
    title: "Hello, and welcome to the Apich blog",
    summary: "Why we are consolidating our web presence, what this blog will cover, and how to follow along.",
    date: "20 February 2026",
    rfc822: "Fri, 20 Feb 2026 09:00:00 +0000",
    iso: "2026-02-20",
    reading_time: "2 min read",
    tag: "Meta",
    body: r#"
<p>This is the start of the official blog of the Apich Organization. We build open-source infrastructure for scientific computing and for a more resilient cyberspace, and until now most of that work was documented in READMEs scattered across several repositories.</p>

<h2>What changes</h2>
<p>Every project site now lives here, under <code>apich.org</code>. One design, one navigation, and one place to find out what a project is, what it does, and how to use it. The old project subdomains forward to the matching pages, so existing links still land somewhere sensible.</p>
<p>Two things stay separate. <strong>aevia</strong> has its own platform and its own site at <a href="https://aevia.apich.org/" target="_blank" rel="noopener noreferrer">aevia.apich.org</a>. Our <strong>team pages</strong> for research and security now live here as well.</p>

<h2>What we will publish</h2>
<ul>
  <li>Release notes for dtact, ensia, bincode-next, rssn, cargo-slide and virtue.</li>
  <li>Engineering notes: scheduler design, obfuscation passes, numerical kernels, serialization formats.</li>
  <li>Security advisories and disclosure timelines.</li>
  <li>Research preprints from the Science &amp; Research Team.</li>
</ul>

<h2>Following along</h2>
<p>There is an <a href="/blog/feed.xml">RSS feed</a>, a <a href="https://apich.zulipchat.com/" target="_blank" rel="noopener noreferrer">Zulip</a> for discussion, and a <a href="https://discord.gg/D5e2czMTT9" target="_blank" rel="noopener noreferrer">Discord</a> for everything else. Code lives on <a href="https://github.com/Apich-Organization" target="_blank" rel="noopener noreferrer">GitHub</a>.</p>
"#,
};

pub fn get(slug: &str) -> Option<&'static Post> {
    ALL.iter().find(|p| p.slug == slug)
}
