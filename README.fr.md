<p align="right"><a href="README.md">English</a> · <b>Français</b></p>

<p align="center">
  <img src="crates/os-app/assets/glstudio.png" width="128" alt="Icône de GreenLemonStudio">
</p>

<h1 align="center">GreenLemonStudio</h1>

<p align="center">
  <b>Un studio de musique gratuit pour Mac, avec une IA qui compose des beats avec toi.</b><br>
  Batterie, mélodies, accords et 808 en quelques secondes, directement sur ton Mac, hors ligne et sans compte.
</p>

<p align="center">
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/overclocker972/GreenLemonStudio?style=flat-square&color=F4C2D7&label=version"></a>
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/overclocker972/GreenLemonStudio/total?style=flat-square&color=8BC34A&label=t%C3%A9l%C3%A9chargements"></a>
  <a href="LICENSE"><img alt="Licence : GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue?style=flat-square"></a>
  <img alt="macOS Apple silicon" src="https://img.shields.io/badge/macOS-Apple%20silicon-black?style=flat-square&logo=apple">
  <img alt="Écrit en Rust" src="https://img.shields.io/badge/fait%20en-Rust-B7410E?style=flat-square&logo=rust">
</p>

<p align="center">
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases/latest"><img alt="Télécharger pour Mac" src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger_pour_Mac-.dmg-F4C2D7?style=for-the-badge&logo=apple&logoColor=white" height="44"></a>
</p>

<p align="center">
  <img src="docs/assets/screenshot.webp" width="860" alt="GreenLemonStudio">
</p>

<p align="center">
  <a href="#-points-forts">Points forts</a> ·
  <a href="#-captures-décran">Captures</a> ·
  <a href="#-installation">Installation</a> ·
  <a href="#-premiers-pas">Premiers pas</a> ·
  <a href="#-lassistant-ia">Assistant IA</a> ·
  <a href="#️-raccourcis-clavier">Raccourcis</a> ·
  <a href="#-faq">FAQ</a> ·
  <a href="#-compiler-depuis-les-sources">Compiler</a>
</p>

---

GreenLemonStudio (GLStudio) est une station de travail audio numérique (DAW) libre et gratuite, écrite en Rust.
C'est un **fork de [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio)** d'ItsAlphaNeon et des
contributeurs de Lemon Studio : le moteur audio, les instruments, les effets, l'arrangeur et la console de mixage
viennent de là. GLStudio ajoute un assistant IA, un nouveau look et un filet de sécurité pour tes projets.

> [!WARNING]
> GLStudio repose sur Lemon Studio, qui est encore en **pré-alpha**. Garde des sauvegardes de tes projets.

## ✨ Points forts

<table>
<tr>
<td width="50%" valign="top">

🤖 **Assistant IA musical**<br>
Batterie, mélodie, accords, basse/808 ou beat complet à partir d'une phrase. Aperçu d'abord, insertion en une
touche, annulation en une étape.

</td>
<td width="50%" valign="top">

🍎 **Apple Intelligence intégrée**<br>
L'IA par défaut tourne sur ton Mac : gratuite, hors ligne, sans clé API, rien à installer. Claude et Ollama sont en
option.

</td>
</tr>
<tr>
<td valign="top">

🫧 **Liquid Glass**<br>
Les fenêtres flottantes sont légèrement translucides, avec un reflet discret. Respecte le réglage macOS « Réduire la
transparence ».

</td>
<td valign="top">

🎞️ **Fonds d'écran animés**<br>
Une vidéo (MP4, MOV, WebM, MKV…) ou un GIF en boucle derrière tes fenêtres, avec flou et voile réglables.

</td>
</tr>
<tr>
<td valign="top">

🎨 **Cinq nouveaux thèmes**<br>
Rose pâle, Rose nuit, Clair, Sombre et Green Lemon. Les thèmes d'origine sont toujours là.

</td>
<td valign="top">

💾 **Sauvegarde auto et récupération**<br>
Ton projet est sauvegardé toutes les 5 minutes. Après un plantage, GLStudio propose de rouvrir ton travail non
enregistré.

</td>
</tr>
<tr>
<td valign="top">

🎹 **Un studio complet**<br>
Arrangeur, piano roll, rack d'instruments, console de mixage et effets, tout vient de Lemon Studio.

</td>
<td valign="top">

🐞 **Bugs corrigés**<br>
Notes bloquées, piste de mixage impossible à supprimer et d'autres. Voir le [CHANGELOG](CHANGELOG.md).

</td>
</tr>
</table>

## 📸 Captures d'écran

<table>
<tr>
<td align="center" width="50%"><img src="docs/assets/screenshot-arranger.webp" alt="Arrangeur"><br><sub><b>Arrangeur</b> : place tes patterns et ton audio</sub></td>
<td align="center" width="50%"><img src="docs/assets/screenshot-piano-roll.webp" alt="Piano roll"><br><sub><b>Piano roll</b> : écris et modifie les notes</sub></td>
</tr>
<tr>
<td align="center"><img src="docs/assets/screenshot-mixer.webp" alt="Console de mixage"><br><sub><b>Console de mixage</b> : pistes, effets et routage</sub></td>
<td align="center"><img src="docs/assets/screenshot-instrument-rack.webp" alt="Rack d'instruments"><br><sub><b>Rack d'instruments</b> : tes sons et le séquenceur pas à pas</sub></td>
</tr>
</table>

<sub>Captures de l'interface de Lemon Studio, sur laquelle GLStudio est construit.</sub>

## 📦 Installation

**Configuration requise :** un Mac avec puce Apple (M1 ou plus récent). Pour l'assistant Apple Intelligence :
macOS 26 ou plus récent, avec Apple Intelligence activée.

1. Télécharge le fichier **`.dmg`** depuis la [dernière version](https://github.com/overclocker972/GreenLemonStudio/releases/latest).
2. Ouvre-le et glisse **GreenLemonStudio** dans **Applications**.
3. Lance-le depuis Applications ou le Launchpad.

<details>
<summary><b>macOS dit qu'il « ne peut pas vérifier » l'app ?</b></summary>

<br>

GreenLemonStudio est gratuit et n'est pas signé avec un certificat développeur Apple payant, donc macOS demande une
confirmation la première fois :

1. Essaie d'ouvrir l'app une fois, puis clique sur **Terminé**.
2. Ouvre **Réglages Système ▸ Confidentialité et sécurité**, descends et clique sur **Ouvrir quand même** à côté de
   GreenLemonStudio.
3. Confirme. Il ne faut le faire qu'une seule fois.

Tu peux aussi faire un clic droit sur l'app dans Applications et choisir **Ouvrir**.

</details>

<details>
<summary><b>Tu veux des fonds d'écran vidéo animés ?</b></summary>

<br>

Les vidéos sont décodées par [`ffmpeg`](https://ffmpeg.org/), qui est facultatif. Installe-le avec
[Homebrew](https://brew.sh/) :

```bash
brew install ffmpeg
```

Sans lui, les images fixes (PNG, JPEG) fonctionnent comme fond d'écran.

</details>

Au premier lancement, GLStudio copie tes réglages de Lemon Studio s'il les trouve. Les originaux ne sont jamais
déplacés ni modifiés.

## 🚀 Premiers pas

1. **Ouvre GreenLemonStudio.** Un projet vide est prêt.
2. **Appuie sur <kbd>⌘</kbd> <kbd>I</kbd>** pour ouvrir l'assistant IA.
3. **Tape une idée**, par exemple *« trap sombre en la mineur, 140 BPM »*, choisis **Beat complet** et appuie sur
   <kbd>Entrée</kbd>.
4. **Écoute l'aperçu**, puis appuie encore sur <kbd>Entrée</kbd> pour l'insérer dans un nouveau pattern.
5. **Appuie sur <kbd>Espace</kbd>** pour lancer la lecture. Ouvre le piano roll (<kbd>F7</kbd>) pour modifier les
   notes et la console de mixage (<kbd>F9</kbd>) pour ajouter des effets.
6. **Enregistre** avec <kbd>⌘</kbd> <kbd>S</kbd> et **exporte** en audio avec <kbd>⌘</kbd> <kbd>R</kbd>.

## 🤖 L'assistant IA

Ouvre-le avec <kbd>⌘</kbd> <kbd>I</kbd> ou **TOOLS ▸ AI assistant...**

### Choisis un fournisseur (une seule fois)

| Fournisseur | Prix | Où ça tourne | Ce qu'il faut |
|---|---|---|---|
| 🍎 **Apple (local)**, par défaut | Gratuit | Sur ton Mac, hors ligne | macOS 26+, puce Apple, Apple Intelligence activée dans **Réglages Système ▸ Apple Intelligence et Siri** |
| ✳️ **Claude** | Payant à l'usage | En ligne | Une clé API de [console.anthropic.com](https://console.anthropic.com/), collée dans le champ **Clé API** |
| 🦙 **Ollama** | Gratuit | Sur ton Mac | [Ollama](https://ollama.com/) installé, puis `ollama pull llama3.1` |

- La première utilisation du modèle Apple peut attendre que le Mac ait fini de le télécharger.
- La clé Claude est rangée dans le **trousseau macOS** (ou lue dans `ANTHROPIC_API_KEY`), jamais dans un fichier.
  **Oublier la clé** la supprime.
- L'adresse par défaut d'Ollama (`http://localhost:11434`) est en général la bonne.

### Modes

| Créer à partir de rien | Travailler sur le pattern ouvert |
|---|---|
| 🥁 **Batterie** | 🔀 **Variation** : une nouvelle version |
| 🎶 **Mélodie** | ➡️ **Continuer** : la suite |
| 🎹 **Accords** | 🎼 **Harmoniser** : ajoute une harmonie |
| 🔊 **Basse / 808** | 🤏 **Humaniser** : petits décalages de timing et de vélocité, comme un vrai musicien |
| 🔥 **Beat complet** : tout d'un coup | |

Choisis la longueur avec **Mesures** : 1, 2, 4 ou 8.

### Comment ça marche

1. Décris ce que tu veux dans **Demande**.
2. <kbd>Entrée</kbd> génère. L'aperçu s'affiche dans la fenêtre.
3. <kbd>Entrée</kbd> à nouveau l'insère dans un **nouveau pattern**. **Effacer** l'abandonne pour réessayer.
   <kbd>Échap</kbd> ferme.
4. Tu as changé d'avis ? <kbd>⌘</kbd> <kbd>Z</kbd> annule l'insertion en une étape.

> [!TIP]
> Le modèle d'Apple est petit : il a ses meilleures idées sur 1 à 4 mesures, et Variation, Continuer et Harmoniser
> marchent mieux sur un pattern court. Humaniser n'utilise aucun modèle. Avec Claude, **Opus** donne les meilleurs
> résultats et **Haiku** est le plus rapide. Avec Ollama, un modèle plus gros (comme `llama3.1:70b`) a de meilleures
> idées mais demande beaucoup de mémoire.

Les requêtes IA tournent sur leur propre thread : **le son ne s'arrête jamais** pendant que l'assistant réfléchit.

## ⌨️ Raccourcis clavier

| Action | Raccourci |
|---|---|
| Lecture / stop | <kbd>Espace</kbd> |
| Assistant IA | <kbd>⌘</kbd> <kbd>I</kbd> |
| Attendre une entrée (était <kbd>⌘</kbd> <kbd>I</kbd> dans Lemon Studio) | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>I</kbd> |
| Annuler / rétablir | <kbd>⌘</kbd> <kbd>Z</kbd> / <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>Z</kbd> |
| Ouvrir / enregistrer / enregistrer sous | <kbd>⌘</kbd> <kbd>O</kbd> / <kbd>⌘</kbd> <kbd>S</kbd> / <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>S</kbd> |
| Exporter l'audio | <kbd>⌘</kbd> <kbd>R</kbd> |
| Arrangeur / rack d'instruments / piano roll | <kbd>F5</kbd> / <kbd>F6</kbd> / <kbd>F7</kbd> |
| Console de mixage / navigateur | <kbd>F9</kbd> / <kbd>⌥</kbd> <kbd>F8</kbd> |
| Tap tempo | <kbd>⌘</kbd> <kbd>F5</kbd> |

## ❓ FAQ

<details>
<summary><b>C'est vraiment gratuit ?</b></summary>

<br>

Oui. GreenLemonStudio est un logiciel libre sous licence GPL. L'IA par défaut (Apple Intelligence) et Ollama sont
gratuits aussi. Seul Claude est payant, facturé par Anthropic à l'usage, et seulement si tu le choisis.

</details>

<details>
<summary><b>Ma musique quitte-t-elle mon Mac ?</b></summary>

<br>

Pas avec Apple (local) ni Ollama : tout reste sur ton Mac. Avec Claude, ta demande et les notes du pattern en cours
sont envoyées à Anthropic pour générer le résultat.

</details>

<details>
<summary><b>Le fournisseur Apple dit qu'il n'est pas disponible.</b></summary>

<br>

Vérifie que tu as macOS 26 ou plus récent, un Mac avec puce Apple, et Apple Intelligence activée dans **Réglages
Système ▸ Apple Intelligence et Siri**. Juste après l'activation, le Mac peut encore télécharger le modèle : attends
quelques minutes et réessaie. En attendant, tu peux passer à Claude ou Ollama.

</details>

<details>
<summary><b>Je peux ouvrir mes projets Lemon Studio ?</b></summary>

<br>

Oui. GLStudio est un fork de Lemon Studio et ouvre les mêmes projets. Tes réglages Lemon Studio sont copiés au
premier lancement, jamais déplacés.

</details>

<details>
<summary><b>GLStudio a planté. J'ai perdu mon travail ?</b></summary>

<br>

Probablement pas. GLStudio sauvegarde automatiquement toutes les 5 minutes, et au lancement suivant il propose
d'ouvrir la dernière sauvegarde automatique.

</details>

<details>
<summary><b>Il y a une version Windows ou Mac Intel ?</b></summary>

<br>

Pas encore. Les versions publiées sont faites pour les Mac avec puce Apple. Tu peux essayer de
[compiler depuis les sources](#-compiler-depuis-les-sources) sur d'autres systèmes, mais ce n'est pas testé.

</details>

## 🆕 Nouveautés

| Version | Points forts |
|---|---|
| **1.0.2** | **Apple Intelligence** devient l'IA par défaut : gratuite, hors ligne, sans clé API. |
| **1.0.1** | Entrée de menu **TOOLS ▸ AI assistant...** |
| **1.0.0** | Première version : assistant IA, Liquid Glass, fonds d'écran animés, thèmes GLStudio, récupération après plantage, corrections de bugs. |

La liste complète est dans le [CHANGELOG](CHANGELOG.md).

## 🔨 Compiler depuis les sources

Il te faut [Rust](https://rustup.rs/) stable (1.89 ou plus récent) et les Command Line Tools de Xcode.

```bash
git clone https://github.com/overclocker972/GreenLemonStudio.git
cd GreenLemonStudio
cargo run -p lemonstudio --release      # compile et lance le programme glstudio
```

Le programme est créé dans `target/release/glstudio`. Le paquet Cargo s'appelle toujours `lemonstudio`, pour que le
fork reste proche de l'original. Les tests, l'organisation du code et les outils sont décrits dans
[docs/development.md](docs/development.md).

## 🤝 Contribuer

Les contributions sont les bienvenues !

- 🐞 Un bug ? [Ouvre une issue](https://github.com/overclocker972/GreenLemonStudio/issues/new).
- 🔧 Tu veux coder ? Fais un fork, crée une branche, lance les tests, puis ouvre une Pull Request.

Si GreenLemonStudio te plaît, une ⭐ sur le dépôt aide d'autres personnes à le trouver.

## 📄 Licence et crédits

- GreenLemonStudio est un logiciel libre sous [licence publique générale GNU](LICENSE) (GPL), version 3 ou (à ton
  choix) toute version ultérieure. Il est fourni **sans aucune garantie**.
- Copyright (C) 2026 ItsAlphaNeon et les contributeurs de Lemon Studio. Les modifications sont Copyright (C) 2026
  overclocker972. Chaque fichier source nomme ses titulaires de droits dans son en-tête.
- Les composants tiers gardent le copyright et la licence de leurs auteurs. Leurs mentions sont dans
  [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
- L'auteur de Lemon Studio demande que son code ne soit pas utilisé dans ArtCraft. C'est une demande, pas une
  condition de la licence.

### Marques

FL Studio est une marque d'Image-Line Software. GreenLemonStudio est un projet indépendant, **ni affilié à, ni
sponsorisé, ni approuvé par Image-Line ou FL Studio**. FL Studio et son format `.flp` ne sont cités que pour décrire
l'interopérabilité. VST et ASIO sont des marques déposées de Steinberg Media Technologies GmbH. Apple, Mac, macOS et
Apple Intelligence sont des marques d'Apple Inc. Lemon Studio appartient à ses auteurs, et GreenLemonStudio n'est pas
un projet officiel de Lemon Studio.
