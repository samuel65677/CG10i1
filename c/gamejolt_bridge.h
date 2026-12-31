#ifndef GAMEJOLT_BRIDGE_H
#define GAMEJOLT_BRIDGE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Game Jolt Game API v1.2 C bridge for Casual Games 10 in 1 (CG10i1).
 *
 * Uses native WinHTTP (HTTPS) + BCrypt (MD5) on Windows with zero external
 * dependencies. Non-Windows builds compile cleanly with stub implementations.
 * Endpoint base: https://api.gamejolt.com/api/game/v1_2/
 */

/* Initializes the bridge with the Game Jolt Game ID and private key.
 * Returns 1 on success, 0 on invalid arguments. */
int gj_init(const char *game_id, const char *private_key);

/* Returns 1 if initialized with game_id and private_key, 0 otherwise. */
int gj_is_initialized(void);

/* Stores user credentials (username + Game Jolt game token) locally without
 * making a network call. Returns 1 on success, 0 on invalid arguments. */
int gj_set_credentials(const char *username, const char *game_token);

/* Returns 1 if credentials are stored/authenticated, 0 otherwise. */
int gj_is_authenticated(void);

/* Clears stored user credentials and resets auth state. */
void gj_clear_credentials(void);

/* Authenticates username + game_token against /users/auth/.
 * Stores credentials and marks authenticated on success.
 * Returns 1 on success, 0 on failure (check gj_last_status()). */
int gj_auth_user(const char *username, const char *game_token);

/* Opens a Game Jolt session via /sessions/open/. Returns 1 on success. */
int gj_session_open(void);

/* Pings an active Game Jolt session via /sessions/ping/. Returns 1 on success. */
int gj_session_ping(void);

/* Closes an active Game Jolt session via /sessions/close/. Returns 1 on success. */
int gj_session_close(void);

/* Submits a score to a Game Jolt scoreboard table via /scores/add/.
 * table_id <= 0 uses the game's primary table.
 * Returns 1 on success, 0 on failure. */
int gj_submit_score(int table_id, int score, const char *score_text, const char *extra_data);

/* Fetches top scores from /scores/ in keypair format into out_buf.
 * table_id <= 0 uses the game's primary table.
 * Returns 1 on success, 0 on failure. */
int gj_fetch_scores(int table_id, int limit, char *out_buf, size_t out_size);

/* Fetches the authenticated user's friend IDs from /friends/ in keypair format.
 * Returns 1 on success, 0 on failure. */
int gj_fetch_friends(char *out_buf, size_t out_size);

/* Fetches user profiles (comma-separated user IDs) from /users/ in keypair format.
 * Returns 1 on success, 0 on failure. */
int gj_fetch_users(const char *user_ids_csv, char *out_buf, size_t out_size);

/* Unlocks a Game Jolt trophy by ID via /trophies/add-achieved/.
 * Returns 1 on success, 0 on failure. */
int gj_unlock_trophy(int trophy_id);

/* Returns a NUL-terminated status string describing the last call. */
const char *gj_last_status(void);

#ifdef __cplusplus
}
#endif

#endif /* GAMEJOLT_BRIDGE_H */
