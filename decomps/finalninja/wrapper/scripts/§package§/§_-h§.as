package §package§
{
   import § each§.*;
   import §_-0k§.*;
   
   public class §_-h§
   {
      
      public static const VERSION:Number = 1.4;
      
      public static const API:Number = 1;
      
      var _loc1_:Boolean = true;
      var _loc2_:Boolean = false;
      if(_loc1_ || _loc1_)
      {
         VERSION = 1.4;
         if(_loc1_ || Boolean(§_-h§))
         {
            API = 1;
         }
      }
      
      public var propName:String;
      
      public var overwriteProps:Array;
      
      public var §_-u§:Boolean;
      
      public var priority:int = 0;
      
      public var activeDisable:Boolean;
      
      public var onInitAllProps:Function;
      
      public var onComplete:Function;
      
      public var onEnable:Function;
      
      public var onDisable:Function;
      
      protected var §_-5§:Array;
      
      protected var §const§:Number = 0;
      
      public function §_-h§()
      {
         var _loc1_:Boolean = true;
         var _loc2_:Boolean = false;
         while(true)
         {
            if(!(_loc2_ && Boolean(this)))
            {
               this.§_-5§ = [];
               if(_loc2_)
               {
                  break;
               }
            }
            super();
            break;
         }
      }
      
      private static function §_-2§(param1:String, param2:§case§) : Boolean
      {
         var _loc8_:Boolean = true;
         var _loc9_:Boolean = false;
         var _loc4_:* = false;
         var _loc5_:Array = null;
         var _loc6_:* = 0;
         var _loc3_:include = param2.§_-0j§;
         while(true)
         {
            if(_loc8_ || Boolean(§_-h§))
            {
               if(param1 != "onInitAllProps")
               {
                  break;
               }
            }
            _loc5_ = [];
            if(_loc8_)
            {
               _loc6_ = 0;
            }
            while(_loc3_)
            {
               var _loc7_:Number;
               _loc5_[_loc7_ = _loc6_++] = _loc3_;
               _loc3_ = _loc3_.§if §;
            }
            if(!(_loc9_ && Boolean(param2)))
            {
               _loc5_.sortOn("priority",Array.NUMERIC | Array.DESCENDING);
               if(_loc8_ || Boolean(param2))
               {
               }
            }
            loop1:
            do
            {
               while(true)
               {
                  §§push(_loc6_);
                  if(!(_loc9_ && Boolean(param1)))
                  {
                     §§push(int(int(§§pop()) - 1));
                     if(_loc9_ && Boolean(_loc3_))
                     {
                        break;
                     }
                  }
                  var _temp_9:* = §§pop();
                  §§push(_temp_9);
                  §§push(_temp_9);
                  if(_loc8_)
                  {
                     §§push(int(§§pop()));
                     if(!_loc9_)
                     {
                        _loc6_ = §§pop();
                        break;
                     }
                  }
                  addr0124:
                  if(§§pop() <= §§pop())
                  {
                     break loop1;
                  }
                  include(_loc5_[_loc6_]).§if § = _loc5_[_loc6_ + 1];
                  if(!(_loc8_ || Boolean(param1)))
                  {
                     break loop1;
                  }
                  continue loop1;
               }
               §§goto(addr0124);
            }
            while(include(_loc5_[_loc6_]).§_-y§ = _loc5_[_loc6_ - 1], _loc8_ || Boolean(_loc3_));
            _loc3_ = param2.§_-0j§ = _loc5_[0];
            break;
         }
         loop2:
         while(true)
         {
            if(_loc3_)
            {
               while(true)
               {
                  §§push(_loc3_.§_-r§);
                  if(!_loc9_)
                  {
                     while(true)
                     {
                        §§push(Boolean(§§pop()));
                        if(!_loc9_)
                        {
                           var _temp_12:* = §§pop();
                           §§push(_temp_12);
                           if(!_temp_12)
                           {
                              break;
                           }
                           if(_loc9_)
                           {
                              break loop2;
                           }
                        }
                        §§pop();
                        if(!_loc9_)
                        {
                           §§push(Boolean(_loc3_.§ set§[param1]));
                           if(!(_loc9_ && Boolean(param1)))
                           {
                              break;
                           }
                           break loop2;
                        }
                        addr0191:
                        §§push(true);
                        if(_loc9_)
                        {
                           break loop2;
                        }
                     }
                     if(!§§pop())
                     {
                        continue loop2;
                     }
                     if(_loc8_)
                     {
                        if(!_loc3_.§ set§.activeDisable)
                        {
                           break;
                        }
                        if(_loc9_)
                        {
                           break;
                        }
                     }
                     §§goto(addr0191);
                  }
                  _loc4_ = §§pop();
                  if(_loc8_ || Boolean(_loc3_))
                  {
                     break;
                  }
                  continue loop2;
               }
               _loc3_.§ set§[param1]();
               if(_loc8_ || Boolean(§_-h§))
               {
                  continue;
               }
            }
            §§push(_loc4_);
            break;
         }
         return §§pop();
      }
      
      public static function §class§(param1:Array) : Boolean
      {
         var _loc4_:Boolean = false;
         var _loc5_:Boolean = true;
         var _loc3_:Object = null;
         if(_loc5_ || Boolean(_loc3_))
         {
            §case§.§import§ = §_-h§.§_-2§;
         }
         var _loc2_:* = int(param1.length);
         loop0:
         while(true)
         {
            §§push(_loc2_);
            if(!_loc4_)
            {
               var _temp_2:* = §§pop();
               §§push(_temp_2);
               §§push(_temp_2);
               if(!(_loc4_ && Boolean(param1)))
               {
                  §§push(int(int(§§pop()) - 1));
               }
               _loc2_ = §§pop();
            }
            if(!§§pop())
            {
               break;
            }
            while(true)
            {
               §§push(param1);
               if(_loc5_)
               {
                  §§push(_loc2_);
                  if(!(_loc5_ || Boolean(_loc3_)))
                  {
                     break;
                  }
                  if(!§§pop()[§§pop()].hasOwnProperty("API"))
                  {
                     continue loop0;
                  }
                  if(!_loc5_)
                  {
                     break loop0;
                  }
                  §§push(param1);
               }
               §§push(_loc2_);
               break;
            }
            _loc3_ = new (§§pop()[§§pop()] as Class)();
            if(_loc5_)
            {
               §case§.§_-0G§[_loc3_.propName] = param1[_loc2_];
            }
         }
         return true;
      }
      
      public function onInitTween(param1:Object, param2:*, param3:§case§) : Boolean
      {
         var _loc4_:Boolean = true;
         var _loc5_:Boolean = false;
         if(_loc4_)
         {
            this.§var §(param1,this.propName,param1[this.propName],param2,this.propName);
         }
         return true;
      }
      
      protected function §var §(param1:Object, param2:String, param3:Number, param4:*, param5:String = null) : void
      {
         var _loc7_:Boolean = false;
         var _loc8_:Boolean = true;
         var _loc6_:* = NaN;
         loop0:
         while(true)
         {
            while(true)
            {
               if(_loc8_)
               {
                  if(param4 == null)
                  {
                     break;
                  }
                  if(!_loc8_)
                  {
                     break loop0;
                  }
               }
               if(typeof param4 == "number")
               {
                  if(!_loc7_)
                  {
                     break loop0;
                  }
               }
               else
               {
                  while(true)
                  {
                     §§push(Number(param4));
                     if(_loc8_ || Boolean(param3))
                     {
                        §§goto(addr0082);
                     }
                     §§goto(addr0089);
                  }
                  §§goto(addr008c);
               }
               §§goto(addr00ab);
            }
            return;
         }
         while(true)
         {
            §§push(Number(param4) - param3);
            if(_loc8_ || Boolean(param1))
            {
               §§push(Number(§§pop()));
               if(!_loc7_)
               {
                  addr0082:
                  §§push(Number(§§pop()));
                  if(_loc7_)
                  {
                     break;
                  }
               }
            }
            addr0089:
            _loc6_ = §§pop();
            §§push(_loc6_);
            break;
         }
         addr008c:
         if(§§pop() != 0)
         {
            if(!(_loc7_ && Boolean(param1)))
            {
               addr00ab:
               this.§_-5§[this.§_-5§.length] = new include(param1,param2,param3,_loc6_,param5 || param2,false);
            }
         }
         break loop1;
      }
      
      protected function §_-0J§(param1:Number) : void
      {
         var _loc5_:Boolean = false;
         var _loc6_:Boolean = true;
         var _loc3_:include = null;
         var _loc4_:* = NaN;
         var _loc2_:* = int(this.§_-5§.length);
         loop2:
         while(true)
         {
            loop3:
            while(true)
            {
               loop5:
               while(true)
               {
                  while(true)
                  {
                     if(!(_loc5_ && Boolean(_loc2_)))
                     {
                        if(!this.§_-u§)
                        {
                           break;
                        }
                     }
                     loop0:
                     while(true)
                     {
                        §§push(_loc2_);
                        if(_loc5_)
                        {
                           break loop2;
                        }
                        §§push(int(int(§§pop()) - 1));
                        if(!(_loc6_ || Boolean(_loc2_)))
                        {
                           break loop3;
                        }
                        var _temp_6:* = §§pop();
                        while(true)
                        {
                           §§push(_temp_6);
                           §§push(_temp_6);
                           if(!_loc5_)
                           {
                              §§push(int(§§pop()));
                              if(_loc5_)
                              {
                                 break;
                              }
                              _loc2_ = §§pop();
                              if(_loc5_)
                              {
                                 break loop3;
                              }
                              §§push(-1);
                              if(_loc5_ && Boolean(param1))
                              {
                                 break;
                              }
                           }
                           if(§§pop() <= §§pop())
                           {
                              if(_loc6_)
                              {
                              }
                              return;
                           }
                           §§push(this.§_-5§);
                           if(_loc5_ && Boolean(this))
                           {
                              break loop5;
                           }
                           §§push(_loc2_);
                           if(!_loc6_)
                           {
                              break loop0;
                           }
                           _loc3_ = §§pop()[§§pop()];
                           if(!(_loc5_ && Boolean(this)))
                           {
                              §§push(_loc3_.start);
                              if(!(_loc5_ && Boolean(param1)))
                              {
                                 while(true)
                                 {
                                    §§push(_loc3_.§_-0p§);
                                    if(!_loc5_)
                                    {
                                       §§push(§§pop() * param1);
                                       if(!(_loc6_ || Boolean(_loc2_)))
                                       {
                                          break;
                                       }
                                    }
                                    §§push(§§pop() + §§pop());
                                    if(_loc6_ || Boolean(_loc3_))
                                    {
                                       §§push(Number(§§pop()));
                                       if(!_loc5_)
                                       {
                                          var _temp_13:* = §§pop();
                                          §§push(_temp_13);
                                          §§push(_temp_13);
                                          break;
                                       }
                                    }
                                 }
                                 _loc4_ = §§pop();
                              }
                              if(§§pop() <= 0)
                              {
                                 _loc3_.§ set§[_loc3_.§ use§] = _loc4_ - 0.5 >> 0;
                                 continue loop0;
                              }
                              if(!_loc5_)
                              {
                                 _loc3_.§ set§[_loc3_.§ use§] = _loc4_ + 0.5 >> 0;
                                 if(!_loc6_)
                                 {
                                    continue loop0;
                                 }
                              }
                           }
                           continue loop0;
                        }
                        §§goto(addr018c);
                     }
                     §§goto(addr0141);
                  }
                  §§goto(addr016f);
               }
               §§goto(addr0140);
            }
            §§push(int(int(§§pop()) - 1));
            if(!_loc5_)
            {
               break;
            }
            §§goto(addr0194);
         }
         var _temp_2:* = §§pop();
         addr0196:
         §§push(_temp_2);
         §§push(_temp_2);
         if(_loc6_ || Boolean(_loc3_))
         {
            addr018c:
            §§push(int(§§pop()));
            if(!_loc5_)
            {
               _loc2_ = §§pop();
               addr0194:
               §§push(-1);
            }
         }
         if(§§pop() > §§pop())
         {
            §§push(this.§_-5§);
            §§push(_loc2_);
            while(true)
            {
               _loc3_ = §§pop()[§§pop()];
               if(_loc6_ || Boolean(_loc2_))
               {
                  _loc3_.§ set§[_loc3_.§ use§] = _loc3_.start + _loc3_.§_-0p§ * param1;
               }
               addr016f:
               while(true)
               {
                  §§push(_loc2_);
                  if(_loc6_)
                  {
                     break loop3;
                  }
                  §§goto(addr0194);
               }
               §§goto(addr0196);
            }
            addr0141:
         }
      }
      
      public function get changeFactor() : Number
      {
         return this.§const§;
      }
      
      public function set changeFactor(param1:Number) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         if(!(_loc3_ && _loc3_))
         {
            this.§_-0J§(param1);
            if(_loc2_)
            {
               this.§const§ = param1;
            }
         }
      }
      
      public function killProps(param1:Object) : void
      {
         var _loc3_:Boolean = true;
         var _loc4_:Boolean = false;
         var _loc2_:* = int(this.overwriteProps.length);
         loop0:
         while(true)
         {
            loop2:
            while(true)
            {
               loop4:
               while(true)
               {
                  §§push(int(int(_loc2_) - 1));
                  if(!_loc4_)
                  {
                     var _temp_4:* = §§pop();
                     §§push(_temp_4);
                     §§push(_temp_4);
                     if(!(_loc3_ || Boolean(this)))
                     {
                        break;
                     }
                     §§push(int(§§pop()));
                     if(!(_loc3_ || Boolean(param1)))
                     {
                        break loop2;
                     }
                     _loc2_ = §§pop();
                  }
                  §§push(-1);
                  if(_loc3_ || Boolean(param1))
                  {
                     while(true)
                     {
                        if(§§pop() <= §§pop())
                        {
                           if(_loc4_)
                           {
                              break;
                           }
                           §§push(this.§_-5§);
                           if(_loc3_)
                           {
                              addr00c9:
                              §§push(int(§§pop().length));
                              if(_loc3_)
                              {
                                 _loc2_ = §§pop();
                                 §§goto(addr00f3);
                              }
                              §§goto(addr0105);
                           }
                        }
                        else
                        {
                           §§push(this.overwriteProps);
                           if(_loc3_)
                           {
                              loop6:
                              while(true)
                              {
                                 while(true)
                                 {
                                    §§push(_loc2_);
                                    if(_loc3_ || Boolean(_loc2_))
                                    {
                                       §§push(§§pop()[§§pop()] in param1);
                                       if(_loc4_ && Boolean(this))
                                       {
                                          break;
                                       }
                                       if(!§§pop())
                                       {
                                          continue loop4;
                                       }
                                       §§push(this.overwriteProps);
                                       if(!(_loc4_ && Boolean(param1)))
                                       {
                                          §§push(_loc2_);
                                          if(_loc4_)
                                          {
                                             break loop6;
                                          }
                                       }
                                       else
                                       {
                                          §§goto(addr00c9);
                                       }
                                    }
                                    §§push(1);
                                    if(!(_loc3_ || _loc3_))
                                    {
                                       break loop0;
                                    }
                                    §§pop().splice(§§pop(),§§pop());
                                    continue loop4;
                                 }
                                 §§goto(addr00e6);
                              }
                              §§goto(addr00ee);
                           }
                        }
                        §§goto(addr00ed);
                     }
                     return;
                  }
                  break;
               }
               §§goto(addr012c);
            }
            §§push(int(§§pop()));
            if(_loc4_ && Boolean(param1))
            {
               break loop4;
            }
            §§goto(addr0129);
         }
         addr00f0:
         §§pop().splice(§§pop(),§§pop());
         while(true)
         {
            while(true)
            {
               §§push(_loc2_);
               if(_loc3_)
               {
                  addr0105:
                  §§push(int(int(§§pop()) - 1));
                  if(_loc3_ || Boolean(_loc2_))
                  {
                     var _temp_2:* = §§pop();
                     §§push(_temp_2);
                     §§push(_temp_2);
                     if(!_loc4_)
                     {
                        break loop2;
                     }
                     addr0129:
                     _loc2_ = §§pop();
                  }
               }
               §§push(-1);
               break;
            }
            addr012c:
            if(§§pop() <= §§pop())
            {
               break;
            }
            addr00e6:
            if(!(include(this.§_-5§[_loc2_]).§ in§ in param1))
            {
               continue;
            }
            §§goto(addr00f0);
         }
         return;
         addr00f3:
      }
   }
}

