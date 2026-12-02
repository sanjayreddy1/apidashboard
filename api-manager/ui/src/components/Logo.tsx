import React from "react";

interface LogoProps {
  className?: string;
}

export const Logo: React.FC<LogoProps> = ({ className = "h-9 w-9" }) => (
  <svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 128 128"
    fill="none"
    className={className}
    aria-label="ApiPulse Logo"
  >
    <rect width="128" height="128" rx="28" fill="#0A0F1E" />
    <rect
      x="4"
      y="4"
      width="120"
      height="120"
      rx="24"
      stroke="#8FA3C7"
      strokeOpacity="0.32"
      strokeWidth="2.5"
    />
    <circle cx="54" cy="64" r="30" stroke="#8FA3C7" strokeWidth="7" />
    <path d="M54 64H102" stroke="#E87438" strokeWidth="8" strokeLinecap="round" />
    <path d="M84 64V76M96 64V73" stroke="#E87438" strokeWidth="7" strokeLinecap="round" />
    <circle cx="54" cy="64" r="12" fill="#E87438" />
    <path
      d="M24 34L34 34L40 24L47 42L53 34L62 34"
      stroke="#8FA3C7"
      strokeWidth="3"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeOpacity="0.75"
    />
  </svg>
);
