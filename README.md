# ⚡ Central GameSir G7 Pro - Suite v7.0

![Version](https://img.shields.io/badge/version-6.2.0-blue.svg)
![Tauri](https://img.shields.io/badge/Tauri-2.2-FFC131?logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19.0-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-5.7-3178C6?logo=typescript&logoColor=white)
![TailwindCSS](https://img.shields.io/badge/Tailwind_CSS-4.0-06B6D4?logo=tailwindcss&logoColor=white)

Suite desktop independente (Tauri v2 + Rust + React 19 + TypeScript) para gerenciamento de firmware (.UFW / Local), estudio de iluminacao LED da Doca (0-100%), telemetria 8000 Hz e automacao de perfis da familia GameSir G7 Pro.

## ✨ Destaques da Arquitetura

- **Performance Nativa com Baixo Consumo:** Empacotamento ultraleve com **Tauri v2**, substituindo soluções pesadas baseadas em Chromium completo.
- **Integração com o Sistema Operativo:** Suporte nativo para caixas de diálogo do sistema (`plugin-dialog`) e execução/abertura de recursos e aplicações externas (`plugin-opener`).
- **Interface Moderna e Fluida:** Estilização de última geração com **Tailwind CSS v4**, ícones nítidos via **Lucide React** e microinterações suaves com **Motion**.
- **Tipagem Estrita e Build Instantâneo:** Desenvolvido em **TypeScript 5.7** com empacotamento otimizado pelo **Vite 6**.

## 🛠️ Stack Tecnológica

- **Core Desktop:** [Tauri v2](https://v2.tauri.app/) (`@tauri-apps/api`, `plugin-dialog`, `plugin-opener`)
- **Frontend:** [React 19](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)
- **Estilização & UI:** [Tailwind CSS v4](https://tailwindcss.com/), [Motion](https://motion.dev/), [Lucide Icons](https://lucide.dev/)
- **Build Tool:** [Vite 6](https://vite.dev/)

## ⚙️ Como executar o projeto

### Pré-requisitos
- **Node.js** (v20 ou superior recomendado)
- **Rust & Cargo** instalados (necessários para compilar o core do Tauri — [Guia oficial Tauri](https://v2.tauri.app/start/prerequisites/))

### Instalação

1. Clone o repositório:
```bash

git clone [https://github.com/seu-utilizador/central-g7-pro.git](https://github.com/seu-utilizador/central-g7-pro.git)
cd central-g7-pro


## Aviso Legal
Projeto comunitario de codigo aberto sem afiliacao oficial com a GameSir.
