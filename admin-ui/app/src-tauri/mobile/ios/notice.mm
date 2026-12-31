@implementation LososNotice

+ (instancetype)shared {
  static LososNotice *shared;
  static dispatch_once_t once;
  dispatch_once(&once, ^{ shared = [LososNotice new]; });
  return shared;
}

+ (UNNotificationCategory *)category:(NSString *)name options:(UNNotificationActionOptions)options {
  UNNotificationAction *press = [UNNotificationAction actionWithIdentifier:name
                                                                     title:[LososWords say:name]
                                                                   options:options];
  return [UNNotificationCategory categoryWithIdentifier:name actions:@[ press ] intentIdentifiers:@[] options:0];
}

+ (void)begin {
  UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
  center.delegate = [self shared];
  // Paused, the app is not kept running, and only the app itself can go on.
  [center setNotificationCategories:[NSSet setWithObjects:
      [self category:@"pause" options:0],
      [self category:@"resume" options:UNNotificationActionOptionForeground], nil]];
}

// One notification, put again under the same name when what it says changes:
// iOS has none that cannot be swiped away.
static NSString *said;
static NSDate *at;

+ (void)show:(LososRecords *)records {
  NSString *line = [records line];
  if (records.detail) line = [NSString stringWithFormat:@"%@\n%@", line, records.detail];
  // A count that runs up is not worth a notification every second.
  BOOL counting = [records.stage isEqual:@"syncing"] && records.done > 0;
  if ([line isEqual:said] || (counting && at && -at.timeIntervalSinceNow < 10)) return;
  said = line;
  at = [NSDate date];
  UNMutableNotificationContent *content = [UNMutableNotificationContent new];
  content.title = [LososWords say:@"name"];
  content.body = line;
  content.categoryIdentifier = records.paused ? @"resume" : @"pause";
  // Neither lights the screen nor makes a sound.
  content.interruptionLevel = UNNotificationInterruptionLevelPassive;
  UNNotificationRequest *request = [UNNotificationRequest requestWithIdentifier:@"sync"
                                                                        content:content
                                                                        trigger:nil];
  UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
  [center addNotificationRequest:request withCompletionHandler:nil];
}

+ (void)remove {
  if (!said) return;
  said = nil;
  at = nil;
  UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
  [center removeDeliveredNotificationsWithIdentifiers:@[ @"sync" ]];
}

- (void)userNotificationCenter:(UNUserNotificationCenter *)center
    didReceiveNotificationResponse:(UNNotificationResponse *)response
             withCompletionHandler:(void (^)(void))done {
  if ([response.actionIdentifier isEqual:@"pause"]) [LososRecords pause:YES];
  if ([response.actionIdentifier isEqual:@"resume"]) [LososRecords pause:NO];
  done();
}

@end
