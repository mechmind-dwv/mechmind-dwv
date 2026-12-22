import express from "express";
import { rateLimit } from "express-rate-limit";
import { createServer } from "http";
import path from "path";
import { fileURLToPath } from "url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

async function startServer() {
  const app = express();
  const server = createServer(app);

  // Serve static files from dist/public in production
  const staticPath =
    process.env.NODE_ENV === "production"
      ? path.resolve(__dirname, "public")
      : path.resolve(__dirname, "..", "dist", "public");

  // Rate limiting (alerta CodeQL #50 «Missing rate limiting»):
  // protege el servidor de abuso/DoS limitando peticiones por IP.
  // Configurable por entorno sin tocar código:
  //   RATE_LIMIT_WINDOW_MS  ventana en ms (defecto: 15 minutos)
  //   RATE_LIMIT_MAX        peticiones por ventana e IP (defecto: 1000,
  //                         holgado para servir los assets estáticos de la SPA)
  const limiter = rateLimit({
    windowMs: Number(process.env.RATE_LIMIT_WINDOW_MS) || 15 * 60 * 1000,
    limit: Number(process.env.RATE_LIMIT_MAX) || 1000,
    standardHeaders: true,
    legacyHeaders: false,
  });
  app.use(limiter);

  app.use(express.static(staticPath));

  // Handle client-side routing - serve index.html for all routes
  app.get("*", (_req, res) => {
    res.sendFile(path.join(staticPath, "index.html"));
  });

  const port = process.env.PORT || 3000;

  server.listen(port, () => {
    console.log(`Server running on http://localhost:${port}/`);
  });
}

startServer().catch(console.error);
