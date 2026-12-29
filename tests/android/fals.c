/* libandroid.so și liblog.so de probă: ferestrele sunt bucăți de memorie, iar testul citește din ele ultimul cadru. */
#include <jni.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct { int32_t w, h, stride, format; void *bits; uint32_t pad[6]; } Buf;
typedef struct { int refs, dead, w, h, posts, locked, fw, fh; uint32_t *back, *front; } Win;
static Win W[256]; static int late; static pthread_mutex_t M = PTHREAD_MUTEX_INITIALIZER;
static int idof(JNIEnv *e, jobject s) { return (*e)->GetIntField(e, s, (*e)->GetFieldID(e, (*e)->GetObjectClass(e, s), "id", "I")); }
void *ANativeWindow_fromSurface(JNIEnv *e, jobject s) { Win *w = &W[idof(e, s)]; pthread_mutex_lock(&M); w->refs++; pthread_mutex_unlock(&M); return w; }
void ANativeWindow_release(void *p) { pthread_mutex_lock(&M); ((Win *)p)->refs--; pthread_mutex_unlock(&M); }
int32_t ANativeWindow_setBuffersGeometry(void *p, int32_t w, int32_t h, int32_t f) { Win *x = p; if (f != 1 && f != 2) return -22; pthread_mutex_lock(&M); x->w = w; x->h = h; free(x->back); x->back = calloc((size_t)(w + 24) * h, 4); pthread_mutex_unlock(&M); return 0; }
int32_t ANativeWindow_lock(void *p, Buf *b, int32_t *dirty) { Win *x = p; pthread_mutex_lock(&M); if (x->dead) { late++; pthread_mutex_unlock(&M); return -19; } x->locked = 1; if (dirty) { dirty[0] = dirty[1] = 0; dirty[2] = x->w; dirty[3] = x->h; } *b = (Buf){x->w, x->h, x->w + 24, 1, x->back, {0}}; pthread_mutex_unlock(&M); return x->back ? 0 : -22; }
int32_t ANativeWindow_unlockAndPost(void *p) { Win *x = p; pthread_mutex_lock(&M); if (x->dead) late++; x->locked = 0; x->posts++; size_t n = (size_t)(x->w + 24) * x->h * 4; x->front = realloc(x->front, n); memcpy(x->front, x->back, n); x->fw = x->w; x->fh = x->h; memset(x->back, 0x55, n); pthread_mutex_unlock(&M); return 0; }
int __android_log_write(int p, const char *t, const char *s) { fprintf(stderr, "[log] %s: %s\n", t, s); return 1; }
JNIEXPORT jintArray JNICALL Java_android_view_Surface_cadru(JNIEnv *e, jobject s) {
  Win *x = &W[idof(e, s)]; pthread_mutex_lock(&M); if (!x->posts) { pthread_mutex_unlock(&M); return NULL; }
  jintArray a = (*e)->NewIntArray(e, 2 + x->fw * x->fh); jint d[2] = {x->fw, x->fh}; (*e)->SetIntArrayRegion(e, a, 0, 2, d);
  for (int y = 0; y < x->fh; y++) (*e)->SetIntArrayRegion(e, a, 2 + y * x->fw, x->fw, (jint *)x->front + y * (x->fw + 24));
  pthread_mutex_unlock(&M); return a; }
JNIEXPORT jint JNICALL Java_android_view_Surface_cadre(JNIEnv *e, jobject s) { return W[idof(e, s)].posts; }
JNIEXPORT jint JNICALL Java_android_view_Surface_tarzii(JNIEnv *e, jclass c) { return late; }
JNIEXPORT jint JNICALL Java_android_view_Surface_tinute(JNIEnv *e, jclass c) { int n = 0; for (int i = 0; i < 256; i++) n += W[i].refs; return n; }
JNIEXPORT void JNICALL Java_android_view_Surface_moarta(JNIEnv *e, jobject s) { Win *x = &W[idof(e, s)]; pthread_mutex_lock(&M); x->dead = 1; if (x->locked) late++; pthread_mutex_unlock(&M); }
