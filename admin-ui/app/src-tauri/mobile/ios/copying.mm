// BGContinuedProcessingTask, new in iOS 26: work the person began in the open
// app goes on after they leave it, with its progress on the lock screen. It
// must have an end and keep moving, so it fits a large copy and not the wait
// for the next change, which silence.mm is for.
@implementation LososCopying

static BGTask *copying;

+ (NSString *)name {
  return @"us.dasmat.losos.companion.copy";
}

+ (void)begin {
#if __IPHONE_OS_VERSION_MAX_ALLOWED >= 260000
  if (@available(iOS 26.0, *)) {
    [BGTaskScheduler.sharedScheduler registerForTaskWithIdentifier:[self name]
                                                        usingQueue:dispatch_get_main_queue()
                                                     launchHandler:^(BGTask *task) {
                                                       copying = task;
                                                       task.expirationHandler = ^{
                                                         dispatch_async(dispatch_get_main_queue(), ^{ [self end:NO]; });
                                                       };
                                                       [self look:[LososRecords now]];
                                                     }];
  }
#endif
}

+ (void)end:(BOOL)done {
  [copying setTaskCompletedWithSuccess:done];
  copying = nil;
}

// Ask for one when a large copy runs in the open app, and tell it how far
// the copy is.
+ (void)look:(LososRecords *)records {
#if __IPHONE_OS_VERSION_MAX_ALLOWED >= 260000
  if (@available(iOS 26.0, *)) {
    static BOOL asked;
    BOOL runs = [records.stage isEqual:@"syncing"] && records.total > 0;
    if (copying) {
      BGContinuedProcessingTask *task = (BGContinuedProcessingTask *)copying;
      task.progress.totalUnitCount = MAX(records.total, 1);
      task.progress.completedUnitCount = records.done;
      [task updateTitle:[LososWords say:@"name"] subtitle:[records line]];
      if (!runs) [self end:![records.stage isEqual:@"failed"]];
      return;
    }
    if (!runs) asked = NO;
    BOOL open = UIApplication.sharedApplication.applicationState == UIApplicationStateActive;
    if (asked || !runs || !open || records.total - records.done < 10) return;
    asked = YES;
    BGContinuedProcessingTaskRequest *request =
        [[BGContinuedProcessingTaskRequest alloc] initWithIdentifier:[self name]
                                                               title:[LososWords say:@"name"]
                                                            subtitle:[records line]];
    request.strategy = BGContinuedProcessingTaskRequestSubmissionStrategyFail;
    [BGTaskScheduler.sharedScheduler submitTaskRequest:request error:nil];
  }
#endif
}

@end
