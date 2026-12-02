import React from "react";
import {
  Activity,
  CheckCircle2,
  Download,
  ExternalLink,
  KeyRound,
  Lock,
  Mail,
  Monitor,
  ShieldCheck,
} from "lucide-react";
import { Logo } from "./Logo";

interface DownloadOption {
  os: string;
  arch: string;
  packages: { label: string; filename: string; href: string }[];
}

const RELEASE_BASE = "https://github.com/sanjaykumard/apipulse/releases/latest/download";

const DOWNLOADS: DownloadOption[] = [
  {
    os: "Windows",
    arch: "Windows 10 / 11 (x64)",
    packages: [
      {
        label: "Installer (.msi)",
        filename: "ApiPulse_0.1.0_x64_en-US.msi",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_x64_en-US.msi`,
      },
      {
        label: "Setup (.exe)",
        filename: "ApiPulse_0.1.0_x64-setup.exe",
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
        filename: "ApiPulse_0.1.0_universal.dmg",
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
        filename: "ApiPulse_0.1.0_amd64.AppImage",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_amd64.AppImage`,
      },
      {
        label: "Debian Package (.deb)",
        filename: "ApiPulse_0.1.0_amd64.deb",
        href: `${RELEASE_BASE}/ApiPulse_0.1.0_amd64.deb`,
      },
    ],
  },
];

interface Props {
  onOpenDevPage: () => void;
}

export const AboutDownloadsPage: React.FC<Props> = ({ onOpenDevPage }) => {
  return (
    <div className="mx-auto w-full max-w-6xl space-y-8 p-6">
      {/* Hero */}
      <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0A0F1E] p-8 shadow-xl">
        <div className="flex flex-col items-start gap-6 md:flex-row md:items-center md:justify-between">
          <div className="flex items-center gap-5">
            <Logo className="h-16 w-16 shrink-0" />
            <div>
              <span className="inline-block rounded-full border border-[#E87438]/40 bg-[#E87438]/15 px-3 py-0.5 text-[11px] font-medium text-[#E87438]">
                v0.1.0 · Cross-Platform Desktop App
              </span>
              <h2 className="mt-2 text-2xl font-bold tracking-tight text-white">
                ApiPulse — Unified API Key &amp; Usage Manager
              </h2>
              <p className="mt-1.5 max-w-2xl text-sm text-[#8FA3C7]">
                Store all your API keys locally, probe provider endpoints in real time, and monitor
                rate limits, balances, quotas, and latency from one privacy-first dashboard.
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Feature Details */}
      <section className="grid gap-4 md:grid-cols-3">
        <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
          <KeyRound className="h-5 w-5 text-[#E87438]" />
          <h3 className="mt-3 text-sm font-semibold text-white">Multi-Provider Key Access</h3>
          <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
            Connect OpenAI, Anthropic, Google Gemini, GitHub, Stripe, Cloudflare, or any custom
            REST endpoint. Adding a key immediately verifies it and surfaces live usage metrics.
          </p>
        </div>

        <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
          <Activity className="h-5 w-5 text-[#E87438]" />
          <h3 className="mt-3 text-sm font-semibold text-white">Rate Limits &amp; Latency History</h3>
          <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
            Track remaining request quotas, HTTP status codes, and response latency over time.
            Refresh individual keys or all keys at once with full snapshot history.
          </p>
        </div>

        <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-5">
          <Lock className="h-5 w-5 text-[#E87438]" />
          <h3 className="mt-3 text-sm font-semibold text-white">Local-First &amp; Zero Telemetry</h3>
          <p className="mt-1.5 text-xs leading-relaxed text-[#8FA3C7]">
            All API keys stay on your machine in local SQLite storage and are masked in the UI.
            Direct requests go only to the providers you configure—no third-party cloud sync.
          </p>
        </div>
      </section>

      {/* OS Downloads (Production Release Artifacts Only) */}
      <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
        <div className="mb-5 flex items-center justify-between">
          <div>
            <h3 className="flex items-center gap-2 text-base font-semibold text-white">
              <Monitor className="h-4 w-4 text-[#E87438]" />
              Download ApiPulse for Your OS
            </h3>
            <p className="mt-1 text-xs text-[#8FA3C7]">
              Official standalone desktop installers for Windows, macOS, and Linux.
            </p>
          </div>
          <span className="flex items-center gap-1.5 rounded-full border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-1 text-[11px] text-[#8FA3C7]">
            <ShieldCheck className="h-3.5 w-3.5 text-[#E87438]" />
            Standalone Release Builds
          </span>
        </div>

        <div className="grid gap-4 md:grid-cols-3">
          {DOWNLOADS.map((item) => (
            <div
              key={item.os}
              className="flex flex-col justify-between rounded-xl border border-[#8FA3C7]/20 bg-[#0A0F1E] p-5"
            >
              <div>
                <h4 className="text-sm font-semibold text-white">{item.os}</h4>
                <p className="mt-0.5 text-xs text-[#8FA3C7]">{item.arch}</p>
              </div>
              <div className="mt-4 space-y-2">
                {item.packages.map((pkg) => (
                  <a
                    key={pkg.filename}
                    href={pkg.href}
                    target="_blank"
                    rel="noreferrer"
                    className="flex items-center justify-between rounded-lg border border-[#E87438]/40 bg-[#E87438]/15 px-3 py-2 text-xs font-medium text-[#E87438] transition-colors hover:bg-[#E87438] hover:text-[#0A0F1E]"
                  >
                    <span>{pkg.label}</span>
                    <Download className="h-3.5 w-3.5" />
                  </a>
                ))}
              </div>
            </div>
          ))}
        </div>

        <div className="mt-5 flex flex-wrap items-center gap-4 border-t border-[#8FA3C7]/15 pt-4 text-xs text-[#8FA3C7]">
          <span className="flex items-center gap-1.5">
            <CheckCircle2 className="h-3.5 w-3.5 text-[#E87438]" />
            Built with Rust + Tauri v2 + React
          </span>
          <span className="flex items-center gap-1.5">
            <CheckCircle2 className="h-3.5 w-3.5 text-[#E87438]" />
            Native WebView2 / WebKit rendering
          </span>
        </div>
      </section>

      {/* Developer Footer Banner */}
      <section className="flex flex-col items-start justify-between gap-4 rounded-xl border border-[#8FA3C7]/20 bg-[#0A0F1E] p-5 md:flex-row md:items-center">
        <div>
          <div className="text-xs uppercase tracking-wider text-[#8FA3C7]">Developer</div>
          <div className="mt-0.5 text-sm font-semibold text-white">Sanjay Kumar</div>
          <div className="mt-1 flex flex-wrap items-center gap-4 text-xs text-[#8FA3C7]">
            <a
              href="https://sanjaykumard.vercel.app"
              target="_blank"
              rel="noreferrer"
              className="flex items-center gap-1 text-[#E87438] hover:underline"
            >
              sanjaykumard.vercel.app <ExternalLink className="h-3 w-3" />
            </a>
            <a
              href="mailto:sanjaykumar4112006@gmail.com"
              className="flex items-center gap-1 text-[#8FA3C7] hover:text-white"
            >
              <Mail className="h-3 w-3 text-[#E87438]" /> sanjaykumar4112006@gmail.com
            </a>
          </div>
        </div>
        <button
          onClick={onOpenDevPage}
          className="rounded-lg border border-[#8FA3C7]/30 bg-[#0F162B] px-4 py-2 text-xs font-medium text-white hover:border-[#E87438] hover:text-[#E87438]"
        >
          View Developer Profile
        </button>
      </section>
    </div>
  );
};
