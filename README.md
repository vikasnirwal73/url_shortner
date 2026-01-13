# URL Shortener

A high-performance URL shortener built with Rust, Axum, and Redis.

## Features

- **Fast & Async**: Built on top of the Tokio runtime and Axum web framework.
- **Collision Handling**: Automatically retries with increased ID length if a collision occurs.
- **Expiration**: Shortened URLs expire automatically after 24 hours.
- **Race Condition Safety**: Uses Redis `SET NX` to prevent overwriting existing keys.

## Tech Stack

- **Language**: Rust
- **Web Framework**: [Axum](https://github.com/tokio-rs/axum)
- **Database**: Redis
- **Serialization**: Serde

## Prerequisites

Before running the project, ensure you have the following installed:

- [Rust & Cargo](https://rustup.rs/)
- [Redis](https://redis.io/) (running on `redis://127.0.0.1/`)

## Getting Started

1. **Clone the repository** (if you haven't already):
   ```bash
   git clone <repository_url>
   cd url_shortner
   ```

2. **Start Redis**:
   Make sure your Redis server is running locally.
   ```bash
   redis-server
   ```

3. **Run the application**:
   ```bash
   cargo run
   ```
   The server will start listening on `http://127.0.0.1:3000`.

## API Endpoints

### 1. Health Check
Check if the system is online.

- **URL**: `/`
- **Method**: `GET`
- **Response**: `System Online.`

```bash
curl http://localhost:3000/
```

### 2. Shorten a URL
Create a new shortened URL.

- **URL**: `/shorten`
- **Method**: `POST`
- **Header**: `Content-Type: application/json`
- **Body**:
  ```json
  {
      "url": "https://www.example.com"
  }
  ```
- **Response**:
  ```json
  {
      "short_url": "http://localhost:3000/XyZ123",
      "id": "XyZ123"
  }
  ```

**Example:**
```bash
curl -X POST -H "Content-Type: application/json" \
  -d '{"url": "https://www.google.com"}' \
  http://localhost:3000/shorten
```

### 3. Redirect
Redirect to the original URL using the ID.

- **URL**: `/:id`
- **Method**: `GET`

**Example:**
Open `http://localhost:3000/<id>` in your browser or use curl to see the redirect headers:
```bash
curl -v http://localhost:3000/<your-id>
```

## Configuration

- **Port**: Defaults to `3000`.
- **Redis URL**: Defaults to `redis://127.0.0.1/`.

(These are currently hardcoded in `main.rs`).
