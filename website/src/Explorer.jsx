import {useMemo,useState} from 'react';
import {Link} from 'react-router-dom';
import {ArrowUpRight,BookOpen,Boxes,Code2,Compass,Download,FlaskConical,GalleryVerticalEnd,GitBranch,HeartHandshake,LockKeyhole,Monitor,Search,ShieldCheck,Waypoints,Cloud,LayoutDashboard} from 'lucide-react';
import './explorer.css';

const groups=[
 {id:'start',title:'Découvrir Lumina',intro:'Comprendre le projet, ses objectifs et son état réel.',items:[
  ['Vision du projet','/guides/vision/','Pourquoi Lumina existe et ce qu’il cherche à construire.',Compass,'Essentiel'],
  ['État du projet','/guides/preparation-status/','Ce qui existe, ce qui est en cours et ce qui reste à faire.',LayoutDashboard,'Transparence'],
  ['Feuille de route','/roadmap/','Les jalons techniques et les prochaines étapes.',Waypoints,'Plan'],
  ['Questions fréquentes','/guides/faq/','Réponses sur le projet, le développement et les versions.',BookOpen,'Guide']
 ]},
 {id:'build',title:'Développer',intro:'Architecture, documentation et outils pour contribuer.',items:[
  ['Documentation','/docs/','Guides techniques, décisions et références du projet.',BookOpen,'Docs'],
  ['Architecture','/guides/architecture/','Noyau hybride, services, IPC et isolation.',Boxes,'Technique'],
  ['Portail développeur','/developers/','Dépôt, contribution, tests et workflow.',Code2,'Contribuer'],
  ['Compatibilité matérielle','/hardware/','Cibles x86_64, ARM64 et RISC-V.',Monitor,'Matériel'],
  ['Laboratoire','/lab/','Démonstrations pédagogiques des concepts.',FlaskConical,'Expérimental'],
  ['Bibliothèques open source','/guides/free-libraries/','Catalogue gratuit, licences et stratégie d’intégration.',Code2,'Open source']
 ]},
 {id:'experience',title:'Produit et expérience',intro:'Explorer les interfaces et les futures possibilités.',items:[
  ['Téléchargements','/downloads/','Publications officielles. Aucune ISO publique pour le moment.',Download,'Aucune ISO'],
  ['Galerie UI','/gallery/','Concepts visuels de l’environnement Lumina.',GalleryVerticalEnd,'Concepts'],
  ['Design system','/design-system/','Composants, motifs, animations et interactions.',Boxes,'UI Kit'],
  ['Lumina Cloud','/cloud/','Vision des services connectés facultatifs.',Cloud,'Futur']
 ]},
 {id:'trust',title:'Communauté et confiance',intro:'Participer au projet et signaler les problèmes.',items:[
  ['Communauté','/community/','Discussions et participation sur GitHub.',HeartHandshake,'Public'],
  ['Centre de sécurité','/security-center/','Politique de sécurité et divulgation responsable.',ShieldCheck,'Sécurité'],
  ['Décisions techniques','/guides/decisions/','Choix d’architecture et compromis documentés.',GitBranch,'Référence'],
  ['Informations légales','/guides/legal-status/','État des informations juridiques du projet.',LockKeyhole,'Légal']
 ]}
];
export default function ExplorerPage(){
 const [query,setQuery]=useState(''),[active,setActive]=useState('all');
 const all=useMemo(()=>groups.flatMap(g=>g.items.map(item=>({...{group:g.title},item}))),[]);
 const visible=all.filter(({group,item})=>(active==='all'||groups.find(g=>g.title===group)?.id===active)&&[group,...item.slice(0,3)].join(' ').toLowerCase().includes(query.toLowerCase()));
 return <main className="explorer-page">
  <section className="explorer-hero"><span className="explorer-kicker">LUMINA OS / EXPLORER</span><div className="explorer-hero-grid"><div><h1>Le projet,<br/><em>bien organisé.</em></h1><p>Un point d’entrée pour naviguer dans Lumina : comprendre le projet, développer, explorer l’expérience et participer.</p></div><div className="explorer-orbit"><span>L</span><i/><b/><small>OPEN · MODULAR · BUILDING</small></div></div><div className="explorer-facts"><span><b>04</b> ESPACES</span><span><b>17</b> RESSOURCES</span><span><b>01</b> DÉPÔT PUBLIC</span></div></section>
  <section className="explorer-content"><div className="explorer-heading"><div><span className="explorer-kicker">INDEX DU PORTAIL</span><h2>Trouver sa <em>voie.</em></h2></div><label className="explorer-search"><Search size={17}/><input value={query} onChange={e=>setQuery(e.target.value)} placeholder="Rechercher une page ou un sujet..." aria-label="Rechercher une ressource"/></label></div>
  <div className="explorer-filters"><button className={active==='all'?'active':''} onClick={()=>setActive('all')}>Tout voir</button>{groups.map(g=><button key={g.id} className={active===g.id?'active':''} onClick={()=>setActive(g.id)}>{g.title}</button>)}</div>
  <div className="explorer-grid">{visible.map(({group,item})=>{const [title,url,description,Icon,tag]=item;return <Link className="explorer-card" to={url} key={url}><div className="explorer-card-top"><span><Icon size={19}/></span><small>{tag}</small></div><h3>{title}</h3><p>{description}</p><div className="explorer-card-bottom"><small>{group}</small><ArrowUpRight size={17}/></div></Link>})}</div>
  {!visible.length&&<p className="explorer-empty">Aucune ressource ne correspond à cette recherche.</p>}
  </section>
  <section className="explorer-next"><div><span className="explorer-kicker">POUR COMMENCER</span><h2>Construire, pas seulement <em>parcourir.</em></h2><p>Le développement est public. Consulte les sources, lis le guide contributeur et suis les changements.</p></div><div className="explorer-actions"><a href="https://github.com/LuminaBelgium/lumina-os" target="_blank" rel="noreferrer">Ouvrir GitHub <ArrowUpRight size={16}/></a><Link to="/guides/getting-started/">Guide contributeur <ArrowUpRight size={16}/></Link></div></section>
 </main>;
}
