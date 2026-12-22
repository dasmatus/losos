
// Syncing while another app is in front. The Rust side syncs whenever the
// process runs, so all iOS is asked for is time: half a minute when the app
// goes away, and a turn every so often after that.
#import <BackgroundTasks/BackgroundTasks.h>
#import <UIKit/UIKit.h>

@interface LososBackground : NSObject
@end

@implementation LososBackground

+ (NSString *)name {
  return @"us.dasmat.losos.companion.sync";
}

// Before main, as the system wants its tasks named before launch ends.
+ (void)load {
  [BGTaskScheduler.sharedScheduler registerForTaskWithIdentifier:[self name]
                                                      usingQueue:nil
                                                   launchHandler:^(BGTask *task) {
                                                     [self ask];
                                                     [self run:task];
                                                   }];
  [NSNotificationCenter.defaultCenter addObserver:self
                                         selector:@selector(left)
                                             name:UIApplicationDidEnterBackgroundNotification
                                           object:nil];
}

+ (void)left {
  [self ask];
  UIApplication *app = UIApplication.sharedApplication;
  __block UIBackgroundTaskIdentifier held = [app beginBackgroundTaskWithExpirationHandler:^{
    [app endBackgroundTask:held];
    held = UIBackgroundTaskInvalid;
  }];
}

+ (void)ask {
  BGAppRefreshTaskRequest *request = [[BGAppRefreshTaskRequest alloc] initWithIdentifier:[self name]];
  request.earliestBeginDate = [NSDate dateWithTimeIntervalSinceNow:15 * 60];
  [BGTaskScheduler.sharedScheduler submitTaskRequest:request error:nil];
}

+ (void)run:(BGTask *)task {
  __block BOOL done = NO;
  void (^end)(void) = ^{
    if (!done) [task setTaskCompletedWithSuccess:YES];
    done = YES;
  };
  task.expirationHandler = ^{ dispatch_async(dispatch_get_main_queue(), end); };
  // A pass starts every ten seconds; two of them, and time to spare.
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 25 * NSEC_PER_SEC), dispatch_get_main_queue(), end);
}

@end
