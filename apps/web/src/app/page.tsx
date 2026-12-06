export default function Home() {
  return (
    <>
      <header className="border-b border-gray-200 dark:border-gray-800">
        <nav className="mx-auto flex max-w-5xl items-center justify-between px-4 py-4">
          <span className="text-xl font-bold tracking-tight text-primary">
            La Rifita
          </span>
          <a
            href="https://github.com/jpastucon/La-Rifita"
            target="_blank"
            rel="noopener noreferrer"
            className="text-sm text-gray-500 hover:text-gray-900 dark:hover:text-gray-300 transition-colors"
          >
            GitHub
          </a>
        </nav>
      </header>

      <main className="flex-1">
        {/* Hero */}
        <section className="mx-auto max-w-5xl px-4 py-24 text-center">
          <h1 className="text-4xl font-bold tracking-tight sm:text-5xl lg:text-6xl">
            Rifas solidarias con
            <br />
            <span className="text-primary">sorteo verificable</span>
          </h1>
          <p className="mx-auto mt-6 max-w-2xl text-lg text-gray-600 dark:text-gray-400">
            Plataforma open source para que personas naturales en Chile organicen
            rifas solidarias. Sin custodia de fondos, con un sorteo que cualquiera
            puede verificar.
          </p>
          <div className="mt-10 flex flex-col items-center gap-4 sm:flex-row sm:justify-center">
            <span className="inline-flex items-center rounded-full bg-amber-100 px-4 py-2 text-sm font-medium text-amber-800 dark:bg-amber-900/30 dark:text-amber-300">
              En desarrollo — pronto disponible
            </span>
          </div>
        </section>

        {/* Features */}
        <section className="border-t border-gray-200 dark:border-gray-800 bg-gray-50 dark:bg-gray-900">
          <div className="mx-auto max-w-5xl px-4 py-20">
            <h2 className="text-center text-2xl font-bold tracking-tight sm:text-3xl">
              Transparencia de verdad
            </h2>
            <div className="mt-12 grid gap-8 sm:grid-cols-2 lg:grid-cols-3">
              <FeatureCard
                title="Sorteo verificable"
                description="La lista de boletos se sella antes del cierre. El ganador sale de un número aleatorio público que nadie controla."
              />
              <FeatureCard
                title="Sin custodia de fondos"
                description="La plataforma no toca el dinero. Los pagos van directo al beneficiario."
              />
              <FeatureCard
                title="Código abierto"
                description="Todo el código es público bajo licencia AGPL-3.0. Cualquiera puede auditar, contribuir o verificar."
              />
              <FeatureCard
                title="Cuatro modalidades"
                description="Desde rifas auspiciadas hasta ventas directas entre conocidos, ordenadas de menor a mayor riesgo."
              />
              <FeatureCard
                title="Datos mínimos"
                description="Alias en todo lo público. Cumplimiento de la Ley 21.719 de protección de datos personales."
              />
              <FeatureCard
                title="Auditoría completa"
                description="Cada acción administrativa queda en un registro inmutable que nadie puede borrar ni modificar."
              />
            </div>
          </div>
        </section>

        {/* CTA */}
        <section className="mx-auto max-w-5xl px-4 py-20 text-center">
          <h2 className="text-2xl font-bold tracking-tight sm:text-3xl">
            Proyecto open source
          </h2>
          <p className="mx-auto mt-4 max-w-xl text-gray-600 dark:text-gray-400">
            La Rifita es un proyecto abierto. Puedes seguir el desarrollo,
            reportar ideas o contribuir directamente.
          </p>
          <a
            href="https://github.com/jpastucon/La-Rifita"
            target="_blank"
            rel="noopener noreferrer"
            className="mt-8 inline-flex items-center gap-2 rounded-lg bg-primary px-6 py-3 text-sm font-medium text-white transition-colors hover:bg-primary-dark"
          >
            Ver en GitHub
          </a>
        </section>
      </main>

      <footer className="border-t border-gray-200 dark:border-gray-800">
        <div className="mx-auto max-w-5xl px-4 py-8 text-center text-sm text-gray-500">
          <p>
            La Rifita — Rifas solidarias con sorteo verificable.{" "}
            <a
              href="https://github.com/jpastucon/La-Rifita/blob/main/LICENSE"
              target="_blank"
              rel="noopener noreferrer"
              className="underline hover:text-gray-700 dark:hover:text-gray-300"
            >
              AGPL-3.0
            </a>
          </p>
        </div>
      </footer>
    </>
  );
}

function FeatureCard({
  title,
  description,
}: {
  title: string;
  description: string;
}) {
  return (
    <div className="rounded-xl border border-gray-200 bg-white p-6 dark:border-gray-800 dark:bg-gray-950">
      <h3 className="font-semibold">{title}</h3>
      <p className="mt-2 text-sm leading-relaxed text-gray-600 dark:text-gray-400">
        {description}
      </p>
    </div>
  );
}
