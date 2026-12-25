#include <CoreGraphics/CoreGraphics.h>
// Data and pixels are borrowed for this call. No temporary copies on disk.
static CGPDFDocumentRef document(const unsigned char *data, size_t len) {
    CGDataProviderRef provider = CGDataProviderCreateWithData(NULL,data,len,NULL);
    if (!provider) return NULL;
    CGPDFDocumentRef pdf = CGPDFDocumentCreateWithProvider(provider);
    CGDataProviderRelease(provider);
    return pdf;
}

static int draw(CGPDFDocumentRef pdf, size_t page, unsigned char *pixels,
                size_t width, size_t height, int gray) {
    CGPDFPageRef sheet = CGPDFDocumentGetPage(pdf,page);
    int ok = 0;
    if (sheet && !CGRectIsEmpty(CGPDFPageGetBoxRect(sheet,kCGPDFMediaBox))) {
        CGColorSpaceRef space = gray ? CGColorSpaceCreateDeviceGray() : CGColorSpaceCreateDeviceRGB();
        if (!space) return 0;
        CGContextRef ctx = CGBitmapContextCreate(pixels,width,height,8,gray ? width : width*4,space,
                             gray ? kCGImageAlphaNone :
                             kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
        CGColorSpaceRelease(space);
        if (ctx) {
            CGRect area = CGRectMake(0,0,width,height);
            CGContextSetGrayFillColor(ctx,1,1);
            if (gray) CGContextSetInterpolationQuality(ctx,kCGInterpolationNone);
            CGContextFillRect(ctx,area);
            CGRect box = CGPDFPageGetBoxRect(sheet,kCGPDFMediaBox);
            CGContextScaleCTM(ctx,width / box.size.width,height / box.size.height);
            CGContextTranslateCTM(ctx,-box.origin.x,-box.origin.y);
            CGContextDrawPDFPage(ctx,sheet);
            CGContextRelease(ctx);
            ok = 1;
        }
    }
    return ok;
}

// Only internally generated previews use this entry point in the app.
int render_page(const unsigned char *data, size_t len, size_t page,
                unsigned char *pixels, size_t width, size_t height, int gray) {
    CGPDFDocumentRef pdf = document(data,len);
    if (!pdf) return 0;
    int ok = draw(pdf,page,pixels,width,height,gray);
    CGPDFDocumentRelease(pdf);
    return ok;
}

#ifdef PAPERBAK_WORKER
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <sys/resource.h>
#include <mach/mach.h>
#include <pthread.h>
#include <unistd.h>

// macOS does not enforce RLIMIT_DATA for all VM allocations. Bound
// resident memory independently of the parent UI and its Argon2 budget.
static void *watch_memory(void *unused) {
    (void)unused;
    for (;;) {
        mach_task_basic_info_data_t info;
        mach_msg_type_number_t n=MACH_TASK_BASIC_INFO_COUNT;
        if (task_info(mach_task_self(),MACH_TASK_BASIC_INFO,(task_info_t)&info,&n)!=KERN_SUCCESS ||
            info.resident_size > 1024ULL*1024*1024) _exit(2);
        usleep(100000);
    }
}

// The parent sends a bounded PDF snapshot and 1-based page requests.
// No paths are accepted by this helper. Each reply has a fixed size.
int main(void) {
    struct rlimit cpu = {120,120};
    pthread_t watcher;
    if (setrlimit(RLIMIT_CPU,&cpu) || pthread_create(&watcher,NULL,watch_memory,NULL)) return 1;
    uint32_t len;
    if (fread(&len,4,1,stdin)!=1 || !len || len>128*1024*1024) return 1;
    unsigned char *bytes=malloc(len);
    if (!bytes || fread(bytes,1,len,stdin)!=len) return 1;
    CGPDFDocumentRef pdf=document(bytes,len);
    if (!pdf || !CGPDFDocumentIsUnlocked(pdf)) return 1;
    size_t n=CGPDFDocumentGetNumberOfPages(pdf);
    if (!n || n>255 || putchar((int)n)==EOF || fflush(stdout)) return 1;
    const size_t count=4960*7016;
    unsigned char *pixels=malloc(count);
    if (!pixels) return 1;
    int p;
    while ((p=getchar())!=EOF) {
        if (p<1 || (size_t)p>n || !draw(pdf,p,pixels,4960,7016,1)) return 1;
        if (fwrite(pixels,1,count,stdout)!=count || fflush(stdout)) return 1;
    }
    CGPDFDocumentRelease(pdf);
    free(pixels);
    free(bytes);
    return 0;
}
#endif
