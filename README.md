<div align="center">

<img alt="GreenLemonStudio" src="crates/os-app/assets/glstudio.png" width="128">

# GreenLemonStudio (GLStudio)

<p>
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square"></a>
  <img alt="Version 1.0.1" src="https://img.shields.io/badge/version-1.0.1-F4C2D7?style=flat-square">
  <img alt="macOS Apple silicon" src="https://img.shields.io/badge/macOS-Apple%20silicon-black?style=flat-square">
</p>

**[Français](#français)** · **[English](#english)**

</div>

---

## Français

GreenLemonStudio (GLStudio) est un logiciel libre de production musicale (DAW) écrit en Rust. C'est un **fork de
[Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio)**, créé par ItsAlphaNeon et ses contributeurs. Tout le
moteur audio, les instruments, les effets, la playlist et le mixer viennent de Lemon Studio. GLStudio y ajoute :

- **Assistant IA musical** (Cmd+I). Il génère une batterie, une mélodie, des accords, une basse/808 ou un beat complet,
  et propose Variation, Continuer, Harmoniser et Humaniser sur le pattern courant. Le résultat s'affiche en aperçu
  avant d'être inséré dans un nouveau pattern, et Cmd+Z annule l'insertion d'un coup. Par défaut, il utilise
  **Apple Intelligence**, le modèle intégré au Mac : gratuit, hors ligne, sans clé ni installation. Claude (en ligne,
  clé API) et Ollama (local) restent au choix. La clé API est rangée dans le trousseau macOS (ou lue dans
  `ANTHROPIC_API_KEY`) et n'est jamais écrite dans un fichier. Les requêtes passent par un thread à part : l'audio ne bloque jamais.
- **Liquid Glass.** Les fenêtres flottantes sont légèrement translucides, avec un reflet discret. L'option se trouve
  dans les réglages et respecte « Réduire la transparence » de macOS.
- **Fonds d'écran animés importés.** Une vidéo (MP4, MOV, WebM, MKV…) ou un GIF joue en boucle derrière les fenêtres,
  avec flou et voile réglables. Il faut [`ffmpeg`](https://ffmpeg.org/) (`brew install ffmpeg`) ; sans lui, les images
  fixes (PNG, JPEG) restent possibles.
- **Thèmes GLStudio** (Rose pâle, Rose nuit, Clair, Sombre, Green Lemon). Les thèmes d'origine restent disponibles.
- **Sauvegarde automatique toutes les 5 minutes et récupération après plantage.** Au redémarrage, GLStudio propose de
  rouvrir le travail non enregistré.
- **Correctifs** de plusieurs bugs du dépôt d'origine, dont des notes qui restaient bloquées et une piste du mixer
  impossible à supprimer. Le détail est dans le [CHANGELOG](CHANGELOG.md).

Au premier lancement, GLStudio copie vos réglages Lemon Studio s'il en trouve. Il ne fait que les copier : les
originaux ne sont ni déplacés ni modifiés.

> [!WARNING]
> GLStudio repose sur Lemon Studio, qui est encore en pré-alpha. Gardez des copies de vos projets.

### Installer

Téléchargez `GreenLemonStudio-1.0.1.dmg` depuis la page [Releases](../../releases), ouvrez-le et glissez
GreenLemonStudio dans Applications. L'application n'est pas signée. Au premier lancement, faites un clic droit puis
**Ouvrir**, ou autorisez-la dans Réglages Système → Confidentialité et sécurité.

### Utiliser l'assistant IA

1. **Choisir un fournisseur** (une seule fois).
   - **Apple (local)**, le choix par défaut : rien à installer, rien à payer, tout reste sur le Mac. Il faut
     macOS 26 ou plus récent, un Mac Apple silicon et Apple Intelligence activée dans **Réglages Système ▸ Apple
     Intelligence et Siri**. Le premier usage peut attendre que le Mac ait fini de télécharger le modèle.
   - **Claude** (en ligne, payant à l'usage) : créez une clé API sur
     [console.anthropic.com](https://console.anthropic.com/), puis collez-la dans le champ **Clé API** de
     l'assistant. Elle est rangée dans le Trousseau macOS ; **Oublier la clé** l'efface.
   - **Ollama** (gratuit, tout reste sur le Mac) : installez [Ollama](https://ollama.com/), puis dans un terminal
     `ollama pull llama3.1`. Choisissez **Ollama (local)** dans l'assistant. L'adresse par défaut
     (`http://localhost:11434`) convient dans la plupart des cas.
2. **Ouvrir l'assistant** : **Cmd+I**, ou le menu **TOOLS ▸ AI assistant...**
3. **Décrire ce que vous voulez** dans **Demande**, par exemple « trap sombre en la mineur, 140 BPM ».
4. **Choisir le mode** et la longueur (**Mesures** : 1, 2, 4 ou 8).
   - Créer : **Batterie**, **Mélodie**, **Accords**, **Basse / 808**, **Beat complet**.
   - Partir du pattern ouvert : **Variation**, **Continuer**, **Harmoniser**, **Humaniser** (décale un peu le
     rythme et les vélocités, comme un vrai musicien).
5. **Entrée** lance la génération. L'aperçu s'affiche dans la fenêtre. **Entrée** encore l'insère dans un
   nouveau pattern ; **Effacer** le jette pour réessayer ; **Échap** ferme.
6. Le résultat ne vous plaît pas après l'insertion ? **Cmd+Z** l'annule d'un coup.

Le modèle d'Apple est petit : il donne de bonnes idées pour 1 à 4 mesures, et lit peu de notes à la fois
(Variation, Continuer et Harmoniser demandent un pattern court). Humaniser ne fait appel à aucun modèle.
Avec Claude, **Opus** donne les meilleurs résultats, **Haiku** répond le plus vite. Avec Ollama, un modèle plus
gros (par exemple `llama3.1:70b`) écrit de meilleures idées, mais demande beaucoup de mémoire.

### Compiler depuis les sources

Il faut [Rust](https://rustup.rs/) stable (1.89 ou plus récent).

```bash
git clone https://github.com/overclocker972/GreenLemonStudio.git
cd GreenLemonStudio
cargo run -p lemonstudio --release      # compile puis lance le programme glstudio
```

Le binaire produit est `target/release/glstudio`. Le paquet Cargo s'appelle toujours `lemonstudio` pour rester proche
du dépôt d'origine. Les tests, l'organisation du code et les outils sont décrits dans
[docs/development.md](docs/development.md).

### Licence et crédits

- GreenLemonStudio est distribué sous la [GNU General Public License](LICENSE), version 3 ou (à votre choix) toute
  version ultérieure, **sans aucune garantie**.
- Copyright (C) 2026 ItsAlphaNeon et les contributeurs de Lemon Studio. Modifications : Copyright (C) 2026
  overclocker972. Chaque fichier source nomme ses auteurs dans son en-tête.
- Les composants tiers gardent leurs droits et leurs licences : voir
  [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
- L'auteur de Lemon Studio demande que son code ne soit pas utilisé dans ArtCraft. C'est une demande, pas une
  condition de la licence.

### Marques

FL Studio est une marque d'Image-Line Software. GreenLemonStudio est un projet indépendant : il n'est **ni affilié à
Image-Line ni à FL Studio**, ni soutenu ou approuvé par eux. FL Studio et le format `.flp` ne sont cités que pour
décrire l'interopérabilité. VST et ASIO sont des marques déposées de Steinberg Media Technologies GmbH. Lemon Studio
appartient à ses auteurs ; GreenLemonStudio n'est pas un projet officiel de Lemon Studio.

---

## English

GreenLemonStudio (GLStudio) is a free and open-source digital audio workstation written in Rust. It is a **fork of
[Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio)**, made by ItsAlphaNeon and the Lemon Studio contributors.
The audio engine, instruments, effects, playlist and mixer all come from Lemon Studio. GLStudio adds:

- **A music AI assistant** (Cmd+I). It generates drums, a melody, chords, a bass/808 line or a full beat. It can also
  make a variation of the current pattern, continue, harmonize or humanize it. You preview the result before it goes
  into a new pattern, and Cmd+Z undoes the insert in one step. By default it uses **Apple Intelligence**, the model
  built into the Mac: free, offline, no key, nothing to install. Claude (online, API key) and a local Ollama are
  also available. The API key lives in the macOS Keychain (or in `ANTHROPIC_API_KEY`) and is never written to a file. Requests run on
  their own thread, so audio never blocks.
- **Liquid Glass.** Floating windows are slightly translucent, with a subtle sheen. You can turn it off in the
  settings, and it follows macOS "Reduce transparency".
- **Imported animated wallpapers.** A video (MP4, MOV, WebM, MKV…) or a GIF loops behind the windows, with adjustable
  blur and veil. Videos need [`ffmpeg`](https://ffmpeg.org/) (`brew install ffmpeg`); still pictures (PNG, JPEG) work
  without it.
- **GLStudio themes** ("Rose pâle", "Rose nuit", "Clair", "Sombre", "Green Lemon"). The original themes are still there.
- **Autosave every 5 minutes and crash recovery.** After a crash, GLStudio offers to reopen your unsaved work.
- **Fixes** for several bugs from the original repository, such as stuck notes and a mixer track that could not be
  deleted. The [CHANGELOG](CHANGELOG.md) lists them all.

On first launch, GLStudio copies your Lemon Studio settings if it finds them. The originals are never moved or
changed.

> [!WARNING]
> GLStudio is built on Lemon Studio, which is still pre-alpha. Keep backups of your projects.

### Install

Download `GreenLemonStudio-1.0.1.dmg` from the [Releases](../../releases) page, open it and drag GreenLemonStudio to
Applications. The app isn't signed. The first time, right-click it and choose **Open**, or allow it in System
Settings → Privacy & Security.

### Using the AI assistant

1. **Pick a provider** (once).
   - **Apple (local)**, the default: nothing to install, nothing to pay, nothing leaves your Mac. It needs macOS 26
     or later, an Apple silicon Mac and Apple Intelligence turned on in **System Settings ▸ Apple Intelligence &
     Siri**. The first use may wait until the Mac has finished downloading the model.
   - **Claude** (online, pay per use): create an API key at [console.anthropic.com](https://console.anthropic.com/)
     and paste it into the assistant's **Clé API** field. It is stored in the macOS Keychain; **Oublier la clé**
     removes it.
   - **Ollama** (free, nothing leaves your Mac): install [Ollama](https://ollama.com/), then run
     `ollama pull llama3.1` in a terminal. Choose **Ollama (local)** in the assistant. The default address
     (`http://localhost:11434`) is usually right.
2. **Open the assistant**: **Cmd+I**, or **TOOLS ▸ AI assistant...**
3. **Describe what you want** in **Demande**, for example "dark trap in A minor, 140 BPM".
4. **Pick a mode** and a length (**Mesures**: 1, 2, 4 or 8 bars).
   - Create: **Batterie** (drums), **Mélodie** (melody), **Accords** (chords), **Basse / 808**, **Beat complet**
     (full beat).
   - Start from the open pattern: **Variation**, **Continuer** (continue), **Harmoniser** (harmonize),
     **Humaniser** (humanize: small timing and velocity changes, like a real player).
5. **Enter** generates. The preview shows in the window. **Enter** again inserts it into a new pattern;
   **Effacer** (clear) drops it so you can try again; **Esc** closes.
6. Changed your mind after inserting? **Cmd+Z** undoes it in one step.

Apple's model is small: it has good ideas for 1 to 4 bars and reads few notes at a time (Variation, Continuer and
Harmoniser need a short pattern). Humaniser uses no model at all.
With Claude, **Opus** gives the best results and **Haiku** is the fastest. With Ollama, a bigger model (such as
`llama3.1:70b`) writes better ideas but needs a lot of memory.

### Build from source

You need stable [Rust](https://rustup.rs/) (1.89 or newer).

```bash
git clone https://github.com/overclocker972/GreenLemonStudio.git
cd GreenLemonStudio
cargo run -p lemonstudio --release      # builds and runs the glstudio program
```

The program is built as `target/release/glstudio`. The Cargo package is still called `lemonstudio`, so the fork stays
close to the original. Tests, the code layout and the tools are covered in [docs/development.md](docs/development.md).

### License and credits

- GreenLemonStudio is free software under the [GNU General Public License](LICENSE), version 3 or (at your option) any
  later version. It comes **without any warranty**.
- Copyright (C) 2026 ItsAlphaNeon and the Lemon Studio contributors. Changes are Copyright (C) 2026 overclocker972.
  Each source file names its copyright holders in its header.
- Third-party components keep their authors' copyright and licences. Their notices are in
  [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
- The author of Lemon Studio asks that its code not be used in ArtCraft. This is a request, not a licence term.

### Trademarks

FL Studio is a trademark of Image-Line Software. GreenLemonStudio is an independent project and is **not affiliated
with, sponsored by or endorsed by Image-Line or FL Studio**. FL Studio and its `.flp` format are referred to only to
describe interoperability. VST and ASIO are registered trademarks of Steinberg Media Technologies GmbH. Lemon Studio
belongs to its authors, and GreenLemonStudio is not an official Lemon Studio project.
