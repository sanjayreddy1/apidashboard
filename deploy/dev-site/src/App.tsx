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

export function App() {
  const [copied, setCopied] = useState(false);

  const copyEmail = () => {
    navigator.clipboard.writeText("sanjaykumar4112006@gmail.com").then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    });
  };

  return (
    <div className="min-h-screen bg-[#0A0F1E] text-white">
      <header className="border-b border-[#8FA3C7]/20 px-6 py-4">
        <div className="mx-auto flex max-w-5xl items-center justify-between">
          <div className="flex items-center gap-2.5">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg border border-[#E87438]/40 bg-[#E87438]/15 text-xs font-bold text-[#E87438]">
              SK
            </div>
            <span className="text-sm font-bold tracking-tight">Sanjay Kumar · Dev</span>
          </div>
          <a
            href="https://sanjaykumard.vercel.app"
            target="_blank"
            rel="noreferrer"
            className="flex items-center gap-1.5 rounded-lg bg-[#E87438] px-3 py-1.5 text-xs font-semibold text-[#0A0F1E] hover:opacity-90"
          >
            Portfolio <ExternalLink className="h-3.5 w-3.5" />
          </a>
        </div>
      </header>

      <main className="mx-auto max-w-5xl space-y-6 px-6 py-10">
        <section className="rounded-2xl border border-[#8FA3C7]/20 bg-[#0F162B] p-8 shadow-xl">
          <div className="flex flex-col justify-between gap-6 md:flex-row md:items-center">
            <div>
              <span className="inline-block rounded-full border border-[#E87438]/40 bg-[#E87438]/15 px-3 py-0.5 text-[11px] font-medium text-[#E87438]">
                Developer Profile
              </span>
              <h1 className="mt-3 text-3xl font-bold text-white">Sanjay Kumar</h1>
              <p className="mt-1 text-sm text-[#8FA3C7]">
                Systems &amp; Full-Stack Developer · Rust, Tauri, TypeScript &amp; React
              </p>
              <p className="mt-3 max-w-xl text-xs leading-relaxed text-[#8FA3C7]">
                Building high-performance, local-first developer tools and cross-platform desktop
                applications with memory-safe Rust backends and clean TypeScript interfaces.
              </p>
            </div>

            <div className="flex shrink-0 flex-col gap-2.5">
              <a
                href="https://sanjaykumard.vercel.app"
                target="_blank"
                rel="noreferrer"
                className="flex items-center justify-center gap-2 rounded-lg bg-[#E87438] px-4 py-2.5 text-xs font-semibold text-[#0A0F1E] hover:opacity-90"
              >
                <Globe className="h-4 w-4" />
                sanjaykumard.vercel.app
                <ExternalLink className="h-3.5 w-3.5" />
              </a>
              <a
                href="mailto:sanjaykumar4112006@gmail.com"
                className="flex items-center justify-center gap-2 rounded-lg border border-[#8FA3C7]/30 bg-[#0A0F1E] px-4 py-2.5 text-xs font-medium text-white hover:border-[#E87438]"
              >
                <Mail className="h-4 w-4 text-[#E87438]" />
                sanjaykumar4112006@gmail.com
              </a>
            </div>
          </div>
        </section>

        <section className="grid gap-4 md:grid-cols-2">
          <div className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
            <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
              <Code2 className="h-4 w-4 text-[#E87438]" />
              Core Stack &amp; Expertise
            </h2>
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
            <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
              <Cpu className="h-4 w-4 text-[#E87438]" />
              Engineering Focus
            </h2>
            <ul className="mt-3 space-y-2 text-xs text-[#8FA3C7]">
              <li className="flex items-start gap-2">
                <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
                <span>Local-first architecture with zero telemetry and strong privacy guarantees.</span>
              </li>
              <li className="flex items-start gap-2">
                <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
                <span>Memory-safe Rust concurrency and fast native desktop packaging.</span>
              </li>
              <li className="flex items-start gap-2">
                <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#E87438]" />
                <span>Clean, responsive UI engineering with TypeScript and Tailwind CSS.</span>
              </li>
            </ul>
          </div>
        </section>

        <section className="rounded-xl border border-[#8FA3C7]/20 bg-[#0F162B] p-6">
          <h2 className="text-sm font-semibold text-white">Queries &amp; Contact</h2>
          <p className="mt-1 text-xs text-[#8FA3C7]">
            For project inquiries, technical questions, or collaboration:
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
      </main>
    </div>
  );
}

export default App;
