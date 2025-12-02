# Rust + Astro Full-Stack Starter

This is a starter template for a full-stack web application using Rust (Rocket) for the backend and Astro (React/Tailwind) for the frontend.

## Project Structure

The project uses a unified root structure:

- `app/`: Rust backend code (Rocket)
  - `config/`: Configuration modules
  - `routes/`: API route definitions
  - `http/controllers/`: Request handlers
  - `models/`: Database models
- `src/`: Astro frontend code
  - `pages/`: Application routes
  - `components/`: Reusable UI components
  - `layouts/`: Page layouts
  - `lib/`: Utilities

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Node.js](https://nodejs.org/) (v18+)

## Getting Started

1.  **Install Frontend Dependencies:**

    ```bash
    npm install
    ```

2.  **Run the Development Servers:**

    You need to run both the backend and frontend servers.

    **Backend (Terminal 1):**
    ```bash
    cargo run
    ```
    The API will be available at `http://localhost:8000`.

    **Frontend (Terminal 2):**
    ```bash
    npm run dev
    ```
    The frontend will be available at `http://localhost:4321`.

    The frontend development server is configured to proxy `/api` requests to the backend at `http://localhost:8000`.

## Features

- **Rocket Framework**: Async Rust backend with JSON support.
- **Astro**: Fast frontend framework with React integration.
- **Tailwind CSS**: Utility-first CSS framework.
- **shadcn/ui**: Reusable components built with Radix UI and Tailwind CSS.
- **Unified Structure**: Single repository for both backend and frontend.
- **Proxy Setup**: Seamless development experience with Vite proxy.

## License

MIT
