
// The Rust side syncs whenever the process runs, so all iOS is asked for is
// time: as long as the silence plays (silence.mm), and without it half a
// minute when the app goes away and a turn every so often after that.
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
  [LososCopying begin];
  NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
  [center addObserver:self
             selector:@selector(launched)
                 name:UIApplicationDidFinishLaunchingNotification
               object:nil];
  [center addObserver:self
             selector:@selector(left)
                 name:UIApplicationDidEnterBackgroundNotification
               object:nil];
  [center addObserver:self
             selector:@selector(look)
                 name:UIApplicationDidBecomeActiveNotification
               object:nil];
}

+ (void)launched {
  [LososNotice begin];
  [NSTimer scheduledTimerWithTimeInterval:2 target:self selector:@selector(look) userInfo:nil repeats:YES];
}

// See how syncing is doing, and keep the notification and the silence to it.
+ (void)look {
  static BOOL asked;
  LososRecords *now = [LososRecords now];
  UIApplicationState state = UIApplication.sharedApplication.applicationState;
  if (!now.stays) [LososCopying look:now];
  if (state != UIApplicationStateBackground) {
    [LososSilence stop];
    if (state == UIApplicationStateActive) [LososNotice remove];
    if (asked || !now.wanted || !now.stays) return;
    // Once syncing is on, and not before: it is all the app tells.
    asked = YES;
    UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
    [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert
                          completionHandler:^(BOOL, NSError *){}];
    return;
  }
  if (!now.wanted || !now.stays) {
    [LososSilence stop];
    return [LososNotice remove];
  }
  [LososNotice show:now];
  if (now.paused) [LososSilence stop];
  else [LososSilence play];
}

+ (void)left {
  [self ask];
  UIApplication *app = UIApplication.sharedApplication;
  __block UIBackgroundTaskIdentifier held = [app beginBackgroundTaskWithExpirationHandler:^{
    [app endBackgroundTask:held];
    held = UIBackgroundTaskInvalid;
  }];
  [self look];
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
