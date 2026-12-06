import type { Metadata } from "next";
import { Inter } from "next/font/google";
import "./globals.css";

const inter = Inter({
  variable: "--font-inter",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "La Rifita — Rifas solidarias con sorteo verificable",
  description:
    "Plataforma open source de rifas solidarias para personas naturales en Chile. Sorteo verificable, sin custodia de fondos.",
  openGraph: {
    title: "La Rifita",
    description: "Rifas solidarias con sorteo verificable",
    locale: "es_CL",
    type: "website",
  },
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="es-CL" className={`${inter.variable} antialiased`}>
      <body className="min-h-screen flex flex-col bg-white text-gray-900 dark:bg-gray-950 dark:text-gray-100 font-sans">
        {children}
      </body>
    </html>
  );
}
