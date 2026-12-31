import { useState } from 'react';
import { motion, useReducedMotion } from 'motion/react';
import { ArrowDown, ArrowUpRight, Command, Cpu, Github, Layers3, LockKeyhole, Menu, Network, Radio, ShieldCheck, X } from 'lucide-react';

const fade = { hidden: { opacity: 0, y: 24 }, show: { opacity: 1, y: 0 } };
const commands: Record<string, string[]> = {
  help: ['Commandes disponibles : help, system, memory, ipc, boot'],
  system: ['Lumina OS · architecture cible hybride', 'État : fondations en développement', 'Aucun noyau amorçable disponible.'],
  memory: ['Gestion mémoire : composant prévu du noyau', 'État d’implémentation : à réaliser'],
  ipc: ['IPC : mécanisme central de communication', 'État : conception et spécification'],
  boot: ['UEFI x86_64 : première cible prévue', 'État : bootloader non commencé'],
};

function App() {
  const reduce = useReducedMotion();
  const [active, setActive] = useState('kernel');
  const [platform, setPlatform] = useState('x86_64');
  const [command, setCommand] = useState('help');
  const [menuOpen, setMenuOpen] = useState(false);
  const transition = reduce ? { duration: 0 } : { duration: 0.65, ease: [0.22, 1, 0.36, 1] as const };
  const nodes = [
    { id: 'kernel', no: '01', title: 'Noyau hybride', desc: 'Ordonnancement, mémoire, interruptions et IPC.', tags: ['Rust no_std', 'IPC', 'UEFI'], icon: Cpu },
    { id: 'services', no: '02', title: 'Services isolés', desc: 'Des services utilisateur séparés pour les fichiers, le réseau et le son.', tags: ['Isolation', 'Permissions', 'Services'], icon: ShieldCheck },
    { id: 'graphics', no: '03', title: 'Environnement graphique', desc: 'Composition, fenêtres et gestion des entrées.', tags: ['Compositor', 'Fenêtres', 'Entrées'], icon: Layers3 },
    { id: 'apps', no: '04', title: 'Applications', desc: 'Applications, SDK et gestionnaire de paquets.', tags: ['SDK', 'Apps', 'Paquets'], icon: Command },
  ];
  const selected = nodes.find(n => n.id === active)!;
  const Icon = selected.icon;

  return <main>
    <nav className="nav">
      <a className="wordmark" href="/">LUMINA<span>.</span></a>
      <div className={`nav-links ${menuOpen ? 'open' : ''}`}>
        <a href="#vision" onClick={() => setMenuOpen(false)}>Vision</a><a href="#architecture" onClick={() => setMenuOpen(false)}>Architecture</a><a href="#principles" onClick={() => setMenuOpen(false)}>Principes</a><a href="#roadmap" onClick={() => setMenuOpen(false)}>Roadmap</a>
      </div>
      <a className="nav-cta" href="https://github.com/LuminaBelgium/lumina-os" target="_blank" rel="noreferrer">Explorer GitHub <ArrowUpRight size={15}/></a>
      <button className="menu-toggle" aria-label={menuOpen ? 'Fermer le menu' : 'Ouvrir le menu'} onClick={() => setMenuOpen(!menuOpen)}>{menuOpen ? <X/> : <Menu/>}</button>
    </nav>

    <section className="hero">
      <div className="hero-grid"/>
      <motion.div className="hero-copy" initial="hidden" animate="show" variants={{ hidden: {}, show: { transition: { staggerChildren: .12 } } }}>
        <motion.div className="eyebrow" variants={fade} transition={transition}><i/> UN SYSTÈME EN CONSTRUCTION · OPEN SOURCE</motion.div>
        <motion.h1 variants={fade} transition={transition}>Repenser les<br/><em>fondations.</em></motion.h1>
        <motion.p variants={fade} transition={transition}>Un système d’exploitation indépendant, conçu pour être modulaire, sûr et durable. Construit depuis zéro. Développé au grand jour.</motion.p>
        <motion.div className="hero-actions" variants={fade} transition={transition}><a className="btn-primary" href="#vision">Découvrir Lumina <ArrowUpRight size={16}/></a><a className="btn-text" href="https://github.com/LuminaBelgium/lumina-os" target="_blank" rel="noreferrer">Voir le code source <ArrowUpRight size={16}/></a></motion.div>
        <motion.div className="hero-meta" variants={fade} transition={transition}><span>01 / PROJET INDÉPENDANT</span><span>UEFI · x86_64 · RUST</span></motion.div>
      </motion.div>
      <motion.div className="hero-visual" initial={{ opacity: 0, scale: .88, rotate: -7 }} animate={{ opacity: 1, scale: 1, rotate: 0 }} transition={transition}>
        <div className="visual-orbit orbit-one"/><div className="visual-orbit orbit-two"/><div className="visual-orbit orbit-three"/>
        <div className="visual-core"><div className="core-glyph">L<span>.</span></div></div>
        <span className="visual-label label-top">L / 001<br/>SYSTEM CORE</span><span className="visual-label label-bottom">MODULAR BY DESIGN<br/>BUILDING IN PUBLIC</span>
        <span className="visual-index">LUMINA<br/><b>OS</b></span>
      </motion.div>
      <div className="hero-bottom"><span>UNE NOUVELLE BASE POUR L’INFORMATIQUE</span><a href="#vision">DÉFILER <ArrowDown size={14}/></a></div>
    </section>

    <motion.section id="vision" className="manifesto section-wrap" initial="hidden" whileInView="show" viewport={{ once: true, amount: .3 }} variants={fade} transition={transition}>
      <div className="section-index">01 / LE MANIFESTE</div><div><h2>Le système d’exploitation est la base de tout. <em>Il mérite mieux qu’une boîte noire.</em></h2><p>Lumina explore une autre voie : des composants clairement séparés, des permissions explicites et une architecture que l’on peut examiner. Pas de promesses magiques. Des fondations solides, documentées et construites étape après étape.</p><a className="inline-link" href="/guides/vision/">Lire notre vision <ArrowUpRight size={15}/></a></div>
    </motion.section>

    <section id="architecture" className="architecture section-wrap">
      <div className="section-index">02 / SOUS LE CAPOT</div><div className="architecture-main"><div className="section-heading"><h2>La modularité<br/>au cœur du système.</h2><p>Une architecture hybride inspirée des microkernels : garder le noyau concentré, isoler les services et rendre les échanges explicites.</p></div>
        <div className="architecture-stack">
          {['APPLICATIONS','SERVICES UTILISATEUR','NOYAU HYBRIDE','PLATEFORME'].map((name,i)=><div className={`stack-layer layer-${i}`} key={name}><span>0{i+1}</span><b>{name}</b><small>{[['Apps · SDK · Paquets'],['Fichiers · Réseau · Graphique · Audio'],['Ordonnancement · Mémoire · IPC'],['UEFI · x86_64 · ARM64 ensuite']][i].join('')}</small></div>)}
          <div className="stack-caption">VUE CONCEPTUELLE · ARCHITECTURE CIBLE, NON IMPLÉMENTÉE</div>
        </div>
      </div>
    </section>

    <section className="lab-section">
      <div className="lab-head"><div><div className="section-index">03 / LABORATOIRE INTERACTIF</div><h2>Entrez dans <em>Lumina.</em></h2></div><p>Explorez les concepts qui guident le système. Cette interface présente l’architecture cible, pas un OS déjà opérationnel.</p></div>
      <div className="lab">
        <div className="lab-list">{nodes.map(n=><button key={n.id} className={active===n.id?'selected':''} onClick={()=>setActive(n.id)}><span>{n.no}</span><b>{n.title}</b><ArrowUpRight size={16}/></button>)}</div>
        <motion.article className="lab-detail" key={active} initial={{ opacity: 0, x: 14 }} animate={{ opacity: 1, x: 0 }} transition={transition}>
          <div className="detail-top"><span>COMPONENT / {selected.no}</span><span className="concept"><i/> CONCEPT CIBLE</span></div><Icon size={34} strokeWidth={1.2}/><h3>{selected.title}</h3><p>{selected.desc}</p><div className="tags">{selected.tags.map(t=><span key={t}>{t}</span>)}</div>
        </motion.article>
      </div>
      <div className="terminal">
        <div className="terminal-bar"><span><i/><i/><i/></span><b>lumina-shell · simulation</b><span>DEMO</span></div>
        <div className="terminal-body"><p className="muted">Lumina interactive shell [prototype de démonstration]</p><p>Cette console illustre des commandes prévues. Elle ne démarre pas un vrai noyau.</p><p className="prompt">lumina@demo:~$ {command}</p>{commands[command].map(line=><p key={line}>{line}</p>)}</div>
        <div className="terminal-actions"><span>ESSAYER</span>{Object.keys(commands).map(c=><button className={command===c?'active':''} key={c} onClick={()=>setCommand(c)}>{c}</button>)}</div>
      </div>
      <div className="platform-picker"><div><span className="section-index">CIBLE DE PLATEFORME</span><h3>Une base. Plusieurs architectures.</h3></div><div className="platform-options">{['x86_64','ARM64','RISC-V'].map(p=><button key={p} onClick={()=>setPlatform(p)} className={platform===p?'chosen':''}>{p}</button>)}</div><p>{platform==='x86_64'?'Première cible de développement prévue.':platform==='ARM64'?'Architecture prévue dans une étape ultérieure.':'Objectif à plus long terme.'} <b>Planification uniquement, aucun téléchargement disponible.</b></p></div>
    </section>

    <section id="principles" className="principles section-wrap"><div className="section-index">04 / PRINCIPES</div><div><div className="section-heading"><h2>Conçu avec intention.<br/><em>Pas par habitude.</em></h2><p>Chaque choix doit servir la clarté, la sécurité et la liberté d’évolution.</p></div><div className="principle-grid">
      {[{n:'01 — ARCHITECTURE',t:'Des frontières nettes.',d:'Des services isolés, une communication interprocessus définie et un noyau aussi petit que raisonnable.',i:Network,l:'/guides/architecture/'},{n:'02 — SÉCURITÉ',t:'La sécurité par défaut.',d:'Moindre privilège, isolation et mises à jour vérifiées comme objectifs dès la conception.',i:LockKeyhole,l:'/guides/security/'},{n:'03 — OUVERTURE',t:'Ouvert à l’examen.',d:'Code, décisions et documentation accessibles. La confiance se construit avec des preuves.',i:Github,l:'https://github.com/LuminaBelgium/lumina-os'}].map(item=><motion.article key={item.n} whileHover={reduce?{}:{y:-6}}><span>{item.n}</span><item.i size={28} strokeWidth={1.3}/><h3>{item.t}</h3><p>{item.d}</p><a href={item.l}>Explorer <ArrowUpRight size={14}/></a></motion.article>)}
    </div></div></section>

    <section id="roadmap" className="roadmap"><div className="section-index">05 / TRAJECTOIRE</div><div><h2>Un pas après<br/>l’autre.</h2><p>Un système complet se construit par étapes vérifiables.</p><div className="roadmap-list">{[['01','Fondations','En cours'],['02','Boot UEFI','À venir'],['03','Noyau minimal','À venir'],['04','Services & interface','À venir']].map((s,i)=><div className={i===0?'current':''} key={s[0]}><span>{s[0]}</span><b>{s[1]}</b><small>{s[2]}</small></div>)}</div><a className="inline-link" href="/guides/roadmap/">Voir la feuille de route complète <ArrowUpRight size={15}/></a></div></section>

    <section className="truth section-wrap"><div><div className="section-index">06 / TRANSPARENCE</div><h2>Ambitieux sur la vision. <em>Honnêtes sur l’état.</em></h2><p>Lumina est encore au stade des fondations. Le dépôt contient la documentation et un premier socle Rust testable. Le noyau n’est pas encore amorçable, aucune ISO publique n’est disponible et les services cloud ne sont pas opérationnels.</p><a className="inline-link" href="/guides/feature-status/">Consulter l’état réel du projet <ArrowUpRight size={15}/></a></div><div className="status-card"><div className="status-head"><span>PROJECT STATUS</span><b>EARLY DEVELOPMENT</b></div>{[['Socle documentaire','Disponible'],['Core Rust','Prototype'],['Boot UEFI','Non commencé'],['Image système','Non disponible']].map(r=><div className="status-row" key={r[0]}><span>{r[0]}</span><b>{r[1]}</b></div>)}</div></section>

    <section className="closing"><div className="closing-glow"/><div className="section-index">07 / LA SUITE S’ÉCRIT ENSEMBLE</div><h2>Les fondations<br/><em>commencent ici.</em></h2><p>Explorez le projet, lisez les décisions et aidez-nous à construire quelque chose qui mérite d’exister.</p><a className="btn-primary" href="https://github.com/LuminaBelgium/lumina-os" target="_blank" rel="noreferrer">Rejoindre sur GitHub <ArrowUpRight size={16}/></a></section>
    <footer><a className="wordmark" href="/">LUMINA<span>.</span></a><p>Un système d’exploitation indépendant. Construit publiquement, depuis les fondations.</p><div><a href="/guides/legal-status/">Informations légales</a><a href="/guides/community/">Communauté</a><a href="https://github.com/LuminaBelgium/lumina-os">GitHub <ArrowUpRight size={13}/></a></div><small>© {new Date().getFullYear()} Lumina OS · Projet indépendant</small></footer>
  </main>;
}
export default App;