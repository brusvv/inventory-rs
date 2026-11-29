import React from 'react';
import ReactDOM from 'react-dom/client';
import './style.css';

function App() {
  return <main className="shell">
    <header><div className="mark">DI</div><div><strong>Inventory RS</strong><span>Independent inventory management</span></div><span className="status">Foundation</span></header>
    <section className="hero"><p className="eyebrow">SELF-HOSTED · OPEN ARCHITECTURE</p><h1>Your inventory.<br/><em>Your data.</em></h1><p className="lead">A standalone inventory and finance workspace powered by Rust and PostgreSQL. The foundation is being assembled; no business data has been imported.</p></section>
    <section className="grid">
      {[
        ['01','Catalog','Products, variants and attributes'],
        ['02','Supplies','Procurement, shipments and receiving'],
        ['03','Warehouse','Ledger, stock balances and FIFO'],
        ['04','Orders','Sales, dispatch and returns'],
        ['05','Finance','Commission, COGS and profit'],
        ['06','System','Audit, backup and configuration']
      ].map(([n,title,desc]) => <article key={n}><small>{n}</small><h2>{title}</h2><p>{desc}</p><span>Planned module</span></article>)}
    </section>
    <footer>PostgreSQL is the source of truth · No Google dependency</footer>
  </main>;
}

ReactDOM.createRoot(document.getElementById('root')!).render(<React.StrictMode><App /></React.StrictMode>);
