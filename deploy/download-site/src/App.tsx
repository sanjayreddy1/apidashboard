import React from "react";
import {
  Activity,
  CheckCircle2,
  Download,
  KeyRound,
  Lock,
  Monitor,
  ShieldCheck,
} from "lucide-react";

const RELEASE_BASE = "https://github.com/sanjaykumard/apipulse/releases/latest/download";

const DOWNLOADS = [
  {
    os: "Windows",
    arch: "Windows 10 / 11 (x64)",
    packages: [
      {
        label: "Installer (.msi)",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_x64_en-US.msi`,
      },
      {
        label: "Setup (.exe)",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_x64-setup.exe`,
      },
    ],
  },
  {
    os: "macOS",
    arch: "Apple Silicon & Intel (Universal)",
    packages: [
      {
        label: "Disk Image (.dmg)",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_universal.dmg`,
      },
    ],
  },
  {
    os: "Linux",
    arch: "Ubuntu / Debian / Fedora (x64)",
    packages: [
      {
        label: "AppImage (.AppImage)",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_amd64.AppImage`,
      },
      {
        label: "Debian Package (.deb)",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_amd64.deb`,
      },
    ],
  },
];

const Logo: React.FC<{ className?: string }> = ({ className = "h-12 w-12" }) => (
  <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" fill="none" className={className}>
    <rect width="128" height="128" rx="28" fill="#0A0F1E" />
    <rect x="4" y="4" width="120" height="120" rx="24" stroke="#8FA3C7" strokeOpacity="0.32" strokeWidth="2.5" />
    <circle cx="54" cy="64" r="30" stroke="#8FA3C7" strokeWidth="7" />
    <path d="M54 64H102" stroke="#E87438" strokeWidth="8" strokeLinecap="round" />
    <path d="M84 64V76M96 64V73" stroke="#E87438" strokeWidth="7" strokeLinecap="round" />
    <circle cx="54" cy="64" r="12" fill="#E87438" />
    <path d="M24 34L34 34L40 24L47 42L53 34L62 34" stroke="#8FA3C7" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" strokeOpacity="0.75" />
  </svg>
);

export function App() {
  return (
    <div className="min-h-screen bg-[#0A0F1E] text-white">
      <header className="border-b border-[#8FA3C7]/20 px-6 py-4">
        <div className="mx-auto flex max-w-6xl items-center justify-between">
          <div className="flex items-center gap-3">
            <Logo className="h-9 w-9" />
            <span className="text-base font-bold tracking-tight">ApiPulse</span>
          </div>
          <span className="rounded-full border border-[#E87438]/40 bg-[#E87438]/15 px-3 py-1 text-xs font-medium text-[#E87438]">
            v0.1.0 Release
          </span>
        </div>
      </header>

      <main className="mx-auto max-w-6xl space-y-10 px-6 py-12">
        <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0F162B] p-8 md:p-10">
          <div className="flex flex-col items-start gap-6 md:flex-row md:items-center">
            <Logo className="h-20 w-20 shrink-0" />
            <div>
              <h1 className="text-3xl font-bold tracking-tight text-white">
                Unified API Key &amp; Usage Manager
              </h1>
              <p className="mt-2 max-w-2xl text-sm leading-relaxed text-[#8FA3C7]">
                Store your API keys locally, probe provider endpoints directly, and monitor live
                rate limits, balances, quotas, and latency from one fast desktop dashboard.
              </p>
            </div>
          </div>
        </section>

        <section className="grid gap-4 md:grid-cols-3">
          <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
            <KeyRound className="h-5 w-5 text-[#E87438]" />
            <h2 className="mt-3 text-sm font-semibold">Multi-Provider Access</h2>
            <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
              Supports OpenAI, Anthropic, Google Gemini, GitHub, Stripe, Cloudflare, and custom
              REST endpoints.
            </p>
          </div>
          <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
            <Activity className="h-5 w-5 text-[#E87438]" />
            <h2 className="mt-3 text-sm font-semibold">Live Quotas &amp; Latency</h2>
            <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
              Inspect remaining rate limits, HTTP status codes, and response latency with full
              snapshot history.
            </p>
          </div>
          <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
            <Lock className="h-5 w-5 text-[#E87438]" />
            <h2 className="mt-3 text-sm font-semibold">Local-First Privacy</h2>
            <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
              Keys are stored locally in SQLite and masked in the UI. Zero telemetry and zero
              cloud uploads.
            </p>
          </div>
        </section>

        <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6 md:p-8">
          <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="flex items-center gap-2 text-lg font-semibold">
                <Monitor className="h-5 w-5 text-[#E87438]" />
                Download for Your Operating System
              </h2>
              <p className="mt-1 text-xs text-[#8FA3C7]">
                Select your platform below to download the standalone desktop installer.
              </p>
            </div>
            <span className="flex items-center gap-1.5 rounded-full border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-1 text-xs text-[#8FA3C7]">
              <ShieldCheck className="h-4 w-4 text-[#E87438]" />
              Native Rust + Tauri v2
            </span>
          </div>

          <div className="grid gap-4 md:grid-cols-3">
            {DOWNLOADS.map((item) => (
              <div
                key={item.os}
                className="flex flex-col justify-between rounded-xl border border-[#8FA3C7]/20 bg-[#0A0F1E] p-5"
              >
                <div>
                  <h3 className="text-base font-semibold">{item.os}</h3>
                  <p className="mt-0.5 text-xs text-[#8FA3C7]">{item.arch}</p>
                </div>
                <div className="mt-5 space-y-2.5">
                  {item.packages.map((pkg) => (
                    <a
                      key={pkg.label}
                      href={pkg.href}
                      target="_blank"
                      rel="noreferrer"
                      className="flex items-center justify-between rounded-lg border border-[#E87438]/40 bg-[#E87438]/15 px-3.5 py-2.5 text-xs font-medium text-[#E87438] transition-colors hover:bg-[#E87438] hover:text-[#0A0F1E]"
                    >
                      <span>{pkg.label}</span>
                      <Download className="h-4 w-4" />
                    </a>
                  ))}
                </div>
              </div>
            ))}
          </div>

          <div className="mt-6 flex flex-wrap gap-4 border-t border-[#8FA3C7]/15 pt-4 text-xs text-[#8FA3C7]">
            <span className="flex items-center gap-1.5">
              <CheckCircle2 className="h-3.5 w-3.5 text-[#E87438]" />
              Standalone desktop installers
            </span>
            <span className="flex items-center gap-1.5">
              <CheckCircle2 className="h-3.5 w-3.5 text-[#E87438]" />
              No account required
            </span>
          </div>
        </section>
      </main>

      <footer className="border-t border-[#8FA3C7]/15 px-6 py-5 text-xs text-[#8FA3C7]">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-2">
          <span>ApiPulse · Developed by Sanjay Kumar</span>
          <span>For queries: sanjaykumar4112006@gmail.com</span>
        </div>
      </footer>
    </div>
  );
}

export default App;
