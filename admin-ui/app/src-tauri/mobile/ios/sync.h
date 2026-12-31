// Syncing on an iPhone while another app is in front. The files of this
// folder are put one after another at the end of the generated main.mm
// (scripts/tauri-mobile.sh), so none of them includes another.
#import <AVFoundation/AVFoundation.h>
#import <BackgroundTasks/BackgroundTasks.h>
#import <UIKit/UIKit.h>
#import <UserNotifications/UserNotifications.h>

// How syncing is doing with every box it is on for (records.mm).
@interface LososRecords : NSObject
@property(nonatomic, readonly) BOOL wanted;
@property(nonatomic, readonly) BOOL paused;
// Whether the person has it go on in the background, by silence.mm.
@property(nonatomic, readonly) BOOL stays;
@property(nonatomic, readonly) NSString *stage;
@property(nonatomic, readonly) NSInteger done;
@property(nonatomic, readonly) NSInteger total;
@property(nonatomic, readonly) NSString *detail;
+ (LososRecords *)now;
+ (void)pause:(BOOL)on;
- (NSString *)line;
@end

// The app's few native words in the person's language (words.mm).
@interface LososWords : NSObject
+ (NSString *)say:(NSString *)name;
@end

// The notification that says how it goes (notice.mm).
@interface LososNotice : NSObject <UNUserNotificationCenterDelegate>
+ (void)begin;
+ (void)show:(LososRecords *)records;
+ (void)remove;
@end

// Sound nobody hears, for which iOS lets the app run on (silence.mm).
@interface LososSilence : NSObject
+ (void)play;
+ (void)stop;
@end

// A large copy that iOS 26 shows and finishes by itself (copying.mm).
@interface LososCopying : NSObject
+ (void)begin;
+ (void)look:(LososRecords *)records;
@end
