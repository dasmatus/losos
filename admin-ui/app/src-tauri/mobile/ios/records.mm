@implementation LososRecords

// Where src/sync.rs keeps the app's own files.
+ (NSString *)home {
  NSString *support =
      NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES).firstObject;
  return [support stringByAppendingPathComponent:@"us.dasmat.losos.companion"];
}

+ (BOOL)has:(NSString *)name in:(NSString *)folder {
  return [NSFileManager.defaultManager fileExistsAtPath:[folder stringByAppendingPathComponent:name]];
}

// The records of losos::sync for the boxes syncing is on for.
+ (NSArray<NSString *> *)all {
  NSString *folder = [[self home] stringByAppendingPathComponent:@"sync"];
  NSMutableArray<NSString *> *found = [NSMutableArray array];
  for (NSString *name in [NSFileManager.defaultManager contentsOfDirectoryAtPath:folder error:nil]) {
    NSString *record = [folder stringByAppendingPathComponent:name];
    if ([self has:@"wanted" in:record]) [found addObject:record];
  }
  return found;
}

+ (LososRecords *)now {
  LososRecords *now = [LososRecords new];
  NSArray<NSString *> *all = [self all];
  now->_wanted = all.count > 0;
  now->_stays = ![self has:@"ends-with-window" in:[self home]];
  now->_stage = @"paused";
  // What needs the person goes first.
  NSArray<NSString *> *order = @[ @"failed", @"syncing", @"off", @"synced", @"paused" ];
  NSUInteger worst = order.count;
  NSUInteger paused = 0;
  for (NSString *record in all) {
    NSData *text = [NSData dataWithContentsOfFile:[record stringByAppendingPathComponent:@"status.json"]];
    id read = text ? [NSJSONSerialization JSONObjectWithData:text options:0 error:nil] : nil;
    NSDictionary *status = [read isKindOfClass:NSDictionary.class] ? read : @{};
    BOOL held = [self has:@"paused" in:record];
    if (held) paused++;
    NSString *stage = held ? @"paused" : (status[@"stage"] ?: @"off");
    NSUInteger rank = [order indexOfObject:stage];
    if (rank >= worst) continue;
    worst = rank;
    now->_stage = stage;
    now->_done = [status[@"done"] integerValue];
    now->_total = [status[@"total"] integerValue];
    id detail = status[@"detail"];
    now->_detail = [detail isKindOfClass:NSString.class] ? detail : nil;
  }
  now->_paused = now->_wanted && paused == all.count;
  return now;
}

+ (void)pause:(BOOL)on {
  for (NSString *record in [self all]) {
    NSString *mark = [record stringByAppendingPathComponent:@"paused"];
    if (on) [NSData.data writeToFile:mark atomically:YES];
    else [NSFileManager.defaultManager removeItemAtPath:mark error:nil];
  }
}

- (NSString *)line {
  if (![self.stage isEqual:@"syncing"]) {
    return [LososWords say:[self.stage isEqual:@"off"] ? @"looking" : self.stage];
  }
  if (self.total == 0) return [LososWords say:@"looking"];
  return [NSString stringWithFormat:[LososWords say:@"working"], (long)self.done, (long)self.total];
}

@end
