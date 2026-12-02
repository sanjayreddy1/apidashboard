import React, { useState } from "react";
import { Check, Code2, Copy, Cpu, ExternalLink, Globe, Mail, Terminal } from "lucide-react";

const SKILLS = [
  "Rust & Tauri v2",
  "TypeScript & React",
  "Systems Programming",
  "REST & API Architecture",
  "SQLite & Local-First Apps",
  "Cross-Platform Desktop UI",
];

export const DeveloperPage: React.FC = () => {
  const [copied, setCopied] = useState(false);

  const copyEmail = () => {
    navigator.clipboard.writeText("sanjaykumar4112006@gmail.com").then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    });
  };

  return (
    <div className="mx-auto w-full max-w-4xl space-y-6 p-6">
      {/* Developer Hero Card */}
      <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0A0F1E] p-8 shadow-xl">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-center">
          <div>
            <span className="inline-block rounded-full border border-[#E87438]/40 bg-[#E87438]/15 px-3 py-0.5 text-[11px] font-medium text-[#E87438]">
              Creator &amp; Lead Developer
            </span>
            <h2 className="mt-3 text-2xl font-bold text-white">Sanjay Kumar</h2>
            <p className="mt-1 text-sm text-[#8FA3C7]">
              Systems &amp; Full-Stack Engineer · Building fast, local-first developer tools
            </p>
            <p className="mt-3 max-w-xl text-xs leading-relaxed text-[#8FA3C7]">
              Passionate about high-performance Rust backends, clean TypeScript interfaces, and
              privacy-preserving desktop software. ApiPulse was created to give developers a single,
              trustworthy command center to inspect API keys, quotas, and latency without sending
              credentials to third-party dashboards.
            </p>
          </div>

          <div className="flex shrink-0 flex-col gap-2.5">
            <a
              href="https://sanjaykumard.vercel.app"
              target="_blank"
              rel="noreferrer"
              className="flex items-center justify-center gap-2 rounded-lg bg-[#E87438] px-4 py-2.5 text-xs font-semibold text-[#0A0F1E] transition-opacity hover:opacity-90"
            >
              <Globe className="h-4 w-4" />
              sanjaykumard.vercel.app
              <ExternalLink className="h-3.5 w-3.5" />
            </a>
            <a
              href="mailto:sanjaykumar4112006@gmail.com"
              className="flex items-center justify-center gap-2 rounded-lg border border-[#8FA3C7]/30 bg-[#0F162B] px-4 py-2.5 text-xs font-medium text-white hover:border-[#E87438]"
            >
              <Mail className="h-4 w-4 text-[#E87438]" />
              Contact via Email
            </a>
          </div>
        </div>
      </section>

      {/* Skills & Engineering Focus */}
      <section className="grid gap-4 md:grid-cols-2">
        <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
          <h3 className="flex items-center gap-2 text-sm font-semibold text-white">
            <Code2 className="h-4 w-4 text-[#E87438]" />
            Core Stack &amp; Expertise
          </h3>
          <div className="mt-4 flex flex-wrap gap-2">
            {SKILLS.map((skill) => (
              <span
                key={skill}
                className="rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3 py-1.5 text-xs text-[#8FA3C7]"
              >
                {skill}
              </span>
            ))}
          </div>
        </div>

        <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
          <h3 className="flex items-center gap-2 text-sm font-semibold text-white">
            <Cpu className="h-4 w-4 text-[#E87438]" />
            Engineering Philosophy
          </h3>
          <ul className="mt-3 space-y-2 text-xs text-[#8FA3C7]">
            <li className="flex items-start gap-2">
              <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
              <span>Local-first storage so sensitive API keys never leave your device.</span>
            </li>
            <li className="flex items-start gap-2">
              <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
              <span>Memory-safe Rust concurrency for fast, reliable endpoint probing.</span>
            </li>
            <li className="flex items-start gap-2">
              <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
              <span>Lightweight native desktop packaging across Windows, macOS, and Linux.</span>
            </li>
          </ul>
        </div>
      </section>

      {/* Queries & Support */}
      <section className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
        <h3 className="text-sm font-semibold text-white">Queries, Feedback &amp; Collaboration</h3>
        <p className="mt-1 text-xs text-[#8FA3C7]">
          Have questions about ApiPulse, feature requests, or collaboration inquiries? Reach out
          directly:
        </p>
        <div className="mt-4 flex flex-wrap items-center gap-3">
          <div className="flex items-center gap-2 rounded-lg border border-[#8FA3C7]/25 bg-[#0A0F1E] px-3.5 py-2 font-mono text-xs text-white">
            <Mail className="h-3.5 w-3.5 text-[#E87438]" />
            <span>sanjaykumar4112006@gmail.com</span>
          </div>
          <button
            onClick={copyEmail}
            className="flex items-center gap-1.5 rounded-lg border border-[#8FA3C7]/30 bg-[#0A0F1E] px-3 py-2 text-xs text-[#8FA3C7] hover:border-[#E87438] hover:text-white"
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-emerald-400" /> Copied
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" /> Copy Email
              </>
            )}
          </button>
        </div>
      </section>
    </div>
  );
};
