// Linux PDF subprocess. Same native-endian length, page count and one-based
// requests as the CoreGraphics worker. No input paths or temporary rasters.
#include <poppler.h>
#include <cairo.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/prctl.h>

static int draw(PopplerDocument *pdf, int index, uint8_t *out, int preview) {
    const int w = preview ? 1120 : 4960, h = preview ? 1584 : 7016;
    PopplerPage *page = poppler_document_get_page(pdf, index);
    if (!page) return 0;
    double pw, ph;
    poppler_page_get_size(page, &pw, &ph);
    if (!isfinite(pw) || !isfinite(ph) || pw <= 0 || ph <= 0) {
        g_object_unref(page);
        return 0;
    }
    cairo_surface_t *surface = cairo_image_surface_create(CAIRO_FORMAT_RGB24, w, h);
    cairo_t *ctx = cairo_create(surface);
    cairo_set_source_rgb(ctx, 1, 1, 1);
    cairo_paint(ctx);
    cairo_scale(ctx, w / pw, h / ph);
    poppler_page_render(page, ctx);
    cairo_surface_flush(surface);
    int ok = cairo_status(ctx) == CAIRO_STATUS_SUCCESS &&
             cairo_surface_status(surface) == CAIRO_STATUS_SUCCESS;
    if (ok) {
        const uint8_t *data = cairo_image_surface_get_data(surface);
        int stride = cairo_image_surface_get_stride(surface);
        for (int y = 0; y < h; ++y) {
            const uint32_t *row = (const uint32_t *)(data + y * stride);
            for (int x = 0; x < w; ++x) {
                uint32_t rgb = row[x];
                unsigned r = (rgb >> 16) & 255, g = (rgb >> 8) & 255, b = rgb & 255;
                if (preview) {
                    *out++ = r;
                    *out++ = g;
                    *out++ = b;
                    *out++ = 255;
                } else {
                    *out++ = (77*r + 150*g + 29*b + 128) >> 8;
                }
            }
        }
    }
    cairo_destroy(ctx);
    cairo_surface_destroy(surface);
    g_object_unref(page);
    return ok;
}

int main(int argc, char **argv) {
    const int preview = argc == 2 && !strcmp(argv[1], "--preview");
    if (argc != 1 && !preview) return 1;
    const struct rlimit cpu = {120, 120}, memory = {1ULL << 30, 1ULL << 30}, core = {0, 0};
    if (setrlimit(RLIMIT_CPU, &cpu) || setrlimit(RLIMIT_AS, &memory) ||
        setrlimit(RLIMIT_CORE, &core) || prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)) return 1;
    uint32_t len;
    if (fread(&len, sizeof len, 1, stdin) != 1 || !len || len > 128 * 1024 * 1024) return 1;
    uint8_t *bytes = malloc(len);
    if (!bytes || fread(bytes, 1, len, stdin) != len) return 1;
    GBytes *input = g_bytes_new_static(bytes, len);
    PopplerDocument *pdf = poppler_document_new_from_bytes(input, NULL, NULL);
    if (!pdf) return 1;
    int n = poppler_document_get_n_pages(pdf);
    if (n < 1 || n > 255 || putchar(n) == EOF || fflush(stdout)) return 1;
    size_t count = preview ? 1120 * 1584 * 4 : 4960 * 7016;
    uint8_t *pixels = malloc(count);
    if (!pixels) return 1;
    int p;
    while ((p = getchar()) != EOF) {
        if (p < 1 || p > n || !draw(pdf, p - 1, pixels, preview)) return 1;
        if (fwrite(pixels, 1, count, stdout) != count || fflush(stdout)) return 1;
    }
    g_object_unref(pdf);
    g_bytes_unref(input);
    free(pixels);
    free(bytes);
    return 0;
}
