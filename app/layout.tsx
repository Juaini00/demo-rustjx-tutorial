import type { ReactNode } from "react";

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <>
      <header>
        <nav>
          <a data-rustjx-link href="/">Beranda</a>
        </nav>
      </header>
      {children}
    </>
  );
}
