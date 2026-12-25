#include <CoreGraphics/CoreGraphics.h>
// Data and pixels are borrowed for this call. No temporary copies on disk.
static CGPDFDocumentRef document(const unsigned char *data, size_t len) {
    CGDataProviderRef provider = CGDataProviderCreateWithData(NULL,data,len,NULL);
    if (!provider) return NULL;
    CGPDFDocumentRef pdf = CGPDFDocumentCreateWithProvider(provider);
    CGDataProviderRelease(provider);
    return pdf;
}

size_t pdf_pages(const unsigned char *data, size_t len) {
    CGPDFDocumentRef pdf = document(data,len);
    if (!pdf) return 0;
    size_t n = CGPDFDocumentIsUnlocked(pdf) ? CGPDFDocumentGetNumberOfPages(pdf) : 0;
    CGPDFDocumentRelease(pdf);
    return n;
}

int render_page(const unsigned char *data, size_t len, size_t page,
                unsigned char *pixels, size_t width, size_t height, int gray) {
    CGPDFDocumentRef pdf = document(data,len);
    if (!pdf) return 0;
    CGPDFPageRef sheet = CGPDFDocumentGetPage(pdf,page);
    int ok = 0;
    if (sheet && !CGRectIsEmpty(CGPDFPageGetBoxRect(sheet,kCGPDFMediaBox))) {
        CGColorSpaceRef space = gray ? CGColorSpaceCreateDeviceGray() : CGColorSpaceCreateDeviceRGB();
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
    CGPDFDocumentRelease(pdf);
    return ok;
}
