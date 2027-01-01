#pragma once
// The request lives for one synchronous call. Release every non-null reply once.
char *nanshe_call(const char *request);
void nanshe_free(char *reply);
// Read-only premultiplied RGBA, 396 x 600, valid for the process lifetime.
const unsigned char *nanshe_art(void);
