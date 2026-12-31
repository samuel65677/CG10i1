#include "gamejolt_bridge.h"

#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <winhttp.h>
#include <bcrypt.h>
#endif

#define GJ_STR_MAX 256
#define GJ_URL_MAX 2048
#define GJ_RESP_MAX 65536

static char g_game_id[GJ_STR_MAX] = {0};
static char g_private_key[GJ_STR_MAX] = {0};
static char g_username[GJ_STR_MAX] = {0};
static char g_game_token[GJ_STR_MAX] = {0};
static char g_last_status[GJ_STR_MAX] = "Not initialized";
static int g_initialized = 0;
static int g_authenticated = 0;

static void gj_copy_str(char *dst, size_t dst_size, const char *src) {
    size_t len;
    if (!dst || dst_size == 0) {
        return;
    }
    if (!src) {
        dst[0] = '\0';
        return;
    }
    len = strlen(src);
    if (len >= dst_size) {
        len = dst_size - 1;
    }
    memcpy(dst, src, len);
    dst[len] = '\0';
}

static void gj_url_encode(const char *src, char *dst, size_t dst_size) {
    static const char hex[] = "0123456789ABCDEF";
    size_t j = 0;
    if (!dst || dst_size == 0) {
        return;
    }
    if (!src) {
        dst[0] = '\0';
        return;
    }
    for (size_t i = 0; src[i] != '\0' && j + 4 < dst_size; ++i) {
        unsigned char c = (unsigned char)src[i];
        if (isalnum(c) || c == '-' || c == '_' || c == '.' || c == '~') {
            dst[j++] = (char)c;
        } else {
            dst[j++] = '%';
            dst[j++] = hex[(c >> 4) & 0x0F];
            dst[j++] = hex[c & 0x0F];
        }
    }
    dst[j] = '\0';
}

static int gj_response_is_success(const char *resp) {
    if (!resp) {
        return 0;
    }
    return strstr(resp, "success:\"true\"") != NULL;
}

static void gj_extract_error_message(const char *resp, char *out, size_t out_size) {
    const char *p;
    const char *end;
    size_t len;
    if (!out || out_size == 0) {
        return;
    }
    if (!resp) {
        gj_copy_str(out, out_size, "Empty response");
        return;
    }
    p = strstr(resp, "message:\"");
    if (!p) {
        gj_copy_str(out, out_size, "Request failed");
        return;
    }
    p += 9;
    end = strchr(p, '"');
    if (!end) {
        gj_copy_str(out, out_size, p);
        return;
    }
    len = (size_t)(end - p);
    if (len >= out_size) {
        len = out_size - 1;
    }
    memcpy(out, p, len);
    out[len] = '\0';
}

#ifdef _WIN32

static int gj_md5_hex(const char *input, char out_hex[33]) {
    BCRYPT_ALG_HANDLE h_alg = NULL;
    BCRYPT_HASH_HANDLE h_hash = NULL;
    unsigned char hash[16];
    DWORD hash_len = sizeof(hash);
    NTSTATUS status;
    static const char hex[] = "0123456789abcdef";

    status = BCryptOpenAlgorithmProvider(&h_alg, BCRYPT_MD5_ALGORITHM, NULL, 0);
    if (status < 0) {
        return 0;
    }
    status = BCryptCreateHash(h_alg, &h_hash, NULL, 0, NULL, 0, 0);
    if (status < 0) {
        BCryptCloseAlgorithmProvider(h_alg, 0);
        return 0;
    }
    status = BCryptHashData(h_hash, (PUCHAR)input, (ULONG)strlen(input), 0);
    if (status >= 0) {
        status = BCryptFinishHash(h_hash, hash, hash_len, 0);
    }
    BCryptDestroyHash(h_hash);
    BCryptCloseAlgorithmProvider(h_alg, 0);

    if (status < 0) {
        return 0;
    }
    for (int i = 0; i < 16; ++i) {
        out_hex[i * 2] = hex[(hash[i] >> 4) & 0x0F];
        out_hex[i * 2 + 1] = hex[hash[i] & 0x0F];
    }
    out_hex[32] = '\0';
    return 1;
}

static int gj_http_get_signed(const char *path_and_query, char *out_buf, size_t out_size) {
    char full_url[GJ_URL_MAX];
    char to_sign[GJ_URL_MAX + GJ_STR_MAX];
    char sig[33];
    char signed_path[GJ_URL_MAX + 64];
    wchar_t wpath[GJ_URL_MAX + 64];
    HINTERNET h_session = NULL;
    HINTERNET h_connect = NULL;
    HINTERNET h_request = NULL;
    BOOL ok;
    DWORD avail = 0;
    DWORD read = 0;
    size_t total = 0;

    if (!out_buf || out_size == 0) {
        return 0;
    }
    out_buf[0] = '\0';

    snprintf(full_url, sizeof(full_url), "https://api.gamejolt.com%s", path_and_query);
    snprintf(to_sign, sizeof(to_sign), "%s%s", full_url, g_private_key);
    if (!gj_md5_hex(to_sign, sig)) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Failed to compute MD5 signature");
        return 0;
    }

    snprintf(signed_path, sizeof(signed_path), "%s&signature=%s", path_and_query, sig);
    if (MultiByteToWideChar(CP_UTF8, 0, signed_path, -1, wpath, (int)(sizeof(wpath) / sizeof(wpath[0]))) == 0) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Failed to convert URL to UTF-16");
        return 0;
    }

    h_session = WinHttpOpen(L"CG10i1-GameJolt/1.0", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_NO_PROXY_NAME, WINHTTP_NO_PROXY_BYPASS, 0);
    if (!h_session) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "WinHttpOpen failed");
        return 0;
    }
    WinHttpSetTimeouts(h_session, 6000, 6000, 6000, 8000);

    h_connect = WinHttpConnect(h_session, L"api.gamejolt.com", INTERNET_DEFAULT_HTTPS_PORT, 0);
    if (!h_connect) {
        WinHttpCloseHandle(h_session);
        gj_copy_str(g_last_status, sizeof(g_last_status), "WinHttpConnect failed");
        return 0;
    }

    h_request = WinHttpOpenRequest(h_connect, L"GET", wpath, NULL, WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, WINHTTP_FLAG_SECURE);
    if (!h_request) {
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);
        gj_copy_str(g_last_status, sizeof(g_last_status), "WinHttpOpenRequest failed");
        return 0;
    }

    ok = WinHttpSendRequest(h_request, WINHTTP_NO_ADDITIONAL_HEADERS, 0, WINHTTP_NO_REQUEST_DATA, 0, 0, 0);
    if (ok) {
        ok = WinHttpReceiveResponse(h_request, NULL);
    }
    if (!ok) {
        WinHttpCloseHandle(h_request);
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);
        gj_copy_str(g_last_status, sizeof(g_last_status), "Network request failed");
        return 0;
    }

    do {
        avail = 0;
        if (!WinHttpQueryDataAvailable(h_request, &avail)) {
            break;
        }
        if (avail == 0) {
            break;
        }
        if (total + avail >= out_size) {
            avail = (DWORD)(out_size - total - 1);
            if (avail == 0) {
                break;
            }
        }
        read = 0;
        if (!WinHttpReadData(h_request, out_buf + total, avail, &read)) {
            break;
        }
        total += read;
    } while (avail > 0 && total + 1 < out_size);

    out_buf[total] = '\0';

    WinHttpCloseHandle(h_request);
    WinHttpCloseHandle(h_connect);
    WinHttpCloseHandle(h_session);
    return total > 0 ? 1 : 0;
}

#else

static int gj_http_get_signed(const char *path_and_query, char *out_buf, size_t out_size) {
    (void)path_and_query;
    if (out_buf && out_size > 0) {
        out_buf[0] = '\0';
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "HTTPS bridge only enabled on Windows");
    return 0;
}

#endif

int gj_init(const char *game_id, const char *private_key) {
    if (!game_id || !private_key || game_id[0] == '\0' || private_key[0] == '\0') {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Invalid game_id or private_key");
        return 0;
    }
    gj_copy_str(g_game_id, sizeof(g_game_id), game_id);
    gj_copy_str(g_private_key, sizeof(g_private_key), private_key);
    g_initialized = 1;
    gj_copy_str(g_last_status, sizeof(g_last_status), "Game Jolt bridge initialized");
    return 1;
}

int gj_is_initialized(void) {
    return g_initialized ? 1 : 0;
}

int gj_set_credentials(const char *username, const char *game_token) {
    if (!username || !game_token || username[0] == '\0' || game_token[0] == '\0') {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Invalid username or game_token");
        return 0;
    }
    gj_copy_str(g_username, sizeof(g_username), username);
    gj_copy_str(g_game_token, sizeof(g_game_token), game_token);
    g_authenticated = 1;
    gj_copy_str(g_last_status, sizeof(g_last_status), "Credentials stored");
    return 1;
}

int gj_is_authenticated(void) {
    return g_authenticated ? 1 : 0;
}

void gj_clear_credentials(void) {
    g_username[0] = '\0';
    g_game_token[0] = '\0';
    g_authenticated = 0;
    gj_copy_str(g_last_status, sizeof(g_last_status), "Logged out");
}

int gj_auth_user(const char *username, const char *game_token) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[4096];

    if (!g_initialized) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Bridge not initialized");
        return 0;
    }
    if (!username || !game_token || username[0] == '\0' || game_token[0] == '\0') {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Enter username and Game Token");
        return 0;
    }

    gj_url_encode(username, u_enc, sizeof(u_enc));
    gj_url_encode(game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/users/auth/?game_id=%s&username=%s&user_token=%s&format=keypair",
        g_game_id,
        u_enc,
        t_enc
    );

    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    if (!gj_response_is_success(resp)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(resp, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }

    gj_copy_str(g_username, sizeof(g_username), username);
    gj_copy_str(g_game_token, sizeof(g_game_token), game_token);
    g_authenticated = 1;
    gj_copy_str(g_last_status, sizeof(g_last_status), "Authenticated");
    return 1;
}

int gj_session_open(void) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[2048];

    if (!g_initialized || !g_authenticated) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Not authenticated");
        return 0;
    }
    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/sessions/open/?game_id=%s&username=%s&user_token=%s&format=keypair",
        g_game_id,
        u_enc,
        t_enc
    );
    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    if (!gj_response_is_success(resp)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(resp, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Session opened");
    return 1;
}

int gj_session_ping(void) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[2048];

    if (!g_initialized || !g_authenticated) {
        return 0;
    }
    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/sessions/ping/?game_id=%s&username=%s&user_token=%s&status=active&format=keypair",
        g_game_id,
        u_enc,
        t_enc
    );
    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    return gj_response_is_success(resp) ? 1 : 0;
}

int gj_session_close(void) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[2048];

    if (!g_initialized || !g_authenticated) {
        return 0;
    }
    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/sessions/close/?game_id=%s&username=%s&user_token=%s&format=keypair",
        g_game_id,
        u_enc,
        t_enc
    );
    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    if (!gj_response_is_success(resp)) {
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Session closed");
    return 1;
}

int gj_submit_score(int table_id, int score, const char *score_text, const char *extra_data) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char s_enc[GJ_STR_MAX * 3];
    char e_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[2048];
    const char *label = (score_text && score_text[0] != '\0') ? score_text : "0";

    if (!g_initialized) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Bridge not initialized");
        return 0;
    }
    if (!g_authenticated) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "User not authenticated");
        return 0;
    }

    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    gj_url_encode(label, s_enc, sizeof(s_enc));
    gj_url_encode(extra_data ? extra_data : "", e_enc, sizeof(e_enc));

    if (table_id > 0) {
        snprintf(
            path,
            sizeof(path),
            "/api/game/v1_2/scores/add/?game_id=%s&username=%s&user_token=%s&score=%s&sort=%d&table_id=%d&extra_data=%s&format=keypair",
            g_game_id,
            u_enc,
            t_enc,
            s_enc,
            score,
            table_id,
            e_enc
        );
    } else {
        snprintf(
            path,
            sizeof(path),
            "/api/game/v1_2/scores/add/?game_id=%s&username=%s&user_token=%s&score=%s&sort=%d&extra_data=%s&format=keypair",
            g_game_id,
            u_enc,
            t_enc,
            s_enc,
            score,
            e_enc
        );
    }

    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    if (!gj_response_is_success(resp)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(resp, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Score submitted");
    return 1;
}

int gj_fetch_scores(int table_id, int limit, char *out_buf, size_t out_size) {
    char path[GJ_URL_MAX];
    int lim = limit > 0 ? limit : 10;
    if (lim > 100) {
        lim = 100;
    }
    if (!g_initialized) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Bridge not initialized");
        return 0;
    }
    if (table_id > 0) {
        snprintf(
            path,
            sizeof(path),
            "/api/game/v1_2/scores/?game_id=%s&table_id=%d&limit=%d&format=keypair",
            g_game_id,
            table_id,
            lim
        );
    } else {
        snprintf(
            path,
            sizeof(path),
            "/api/game/v1_2/scores/?game_id=%s&limit=%d&format=keypair",
            g_game_id,
            lim
        );
    }
    if (!gj_http_get_signed(path, out_buf, out_size)) {
        return 0;
    }
    if (!gj_response_is_success(out_buf)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(out_buf, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Scores loaded");
    return 1;
}

int gj_fetch_friends(char *out_buf, size_t out_size) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];

    if (!g_initialized || !g_authenticated) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "User not authenticated");
        return 0;
    }
    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/friends/?game_id=%s&username=%s&user_token=%s&format=keypair",
        g_game_id,
        u_enc,
        t_enc
    );
    if (!gj_http_get_signed(path, out_buf, out_size)) {
        return 0;
    }
    if (!gj_response_is_success(out_buf)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(out_buf, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Friends loaded");
    return 1;
}

int gj_fetch_users(const char *user_ids_csv, char *out_buf, size_t out_size) {
    char ids_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];

    if (!g_initialized) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Bridge not initialized");
        return 0;
    }
    if (!user_ids_csv || user_ids_csv[0] == '\0') {
        gj_copy_str(g_last_status, sizeof(g_last_status), "No user IDs provided");
        return 0;
    }
    gj_url_encode(user_ids_csv, ids_enc, sizeof(ids_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/users/?game_id=%s&user_id=%s&format=keypair",
        g_game_id,
        ids_enc
    );
    if (!gj_http_get_signed(path, out_buf, out_size)) {
        return 0;
    }
    if (!gj_response_is_success(out_buf)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(out_buf, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Users loaded");
    return 1;
}

int gj_unlock_trophy(int trophy_id) {
    char u_enc[GJ_STR_MAX * 3];
    char t_enc[GJ_STR_MAX * 3];
    char path[GJ_URL_MAX];
    char resp[2048];

    if (!g_initialized) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "Bridge not initialized");
        return 0;
    }
    if (!g_authenticated) {
        gj_copy_str(g_last_status, sizeof(g_last_status), "User not authenticated");
        return 0;
    }
    gj_url_encode(g_username, u_enc, sizeof(u_enc));
    gj_url_encode(g_game_token, t_enc, sizeof(t_enc));
    snprintf(
        path,
        sizeof(path),
        "/api/game/v1_2/trophies/add-achieved/?game_id=%s&username=%s&user_token=%s&trophy_id=%d&format=keypair",
        g_game_id,
        u_enc,
        t_enc,
        trophy_id
    );
    if (!gj_http_get_signed(path, resp, sizeof(resp))) {
        return 0;
    }
    if (!gj_response_is_success(resp)) {
        char err[GJ_STR_MAX];
        gj_extract_error_message(resp, err, sizeof(err));
        gj_copy_str(g_last_status, sizeof(g_last_status), err);
        return 0;
    }
    gj_copy_str(g_last_status, sizeof(g_last_status), "Trophy unlocked");
    return 1;
}

const char *gj_last_status(void) {
    return g_last_status;
}
