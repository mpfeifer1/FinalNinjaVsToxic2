package § each§
{
   import §_-0k§.*;
   
   public class §_-08§
   {
      
      public static const §_-0C§:Number = 1.693;
      
      protected static var override:Boolean;
      
      var _loc1_:Boolean = false;
      var _loc2_:Boolean = true;
      if(_loc2_ || _loc1_)
      {
         §_-0C§ = 1.693;
      }
      
      protected var §_-0Z§:Number;
      
      protected var § else§:Boolean;
      
      protected var §else §:Number = -1;
      
      public var vars:Object;
      
      public var §break§:Boolean;
      
      public var gc:Boolean;
      
      public var final:Boolean;
      
      public var timeline:set;
      
      public var § for§:Number;
      
      public var §finally§:Number;
      
      public var §return§:Number;
      
      public var §in §:Number;
      
      public var §_-0A§:Number;
      
      public var §_-0T§:Number;
      
      public var §var§:Number;
      
      public var each:Boolean;
      
      public var §if §:§_-08§;
      
      public var §_-y§:§_-08§;
      
      public var § do§:Boolean;
      
      public var §_-1-§:Boolean;
      
      public var §in§:Boolean;
      
      public var data:*;
      
      public function §_-08§(param1:Number = 0, param2:Object = null)
      {
         var _loc5_:Boolean = true;
         var _loc6_:Boolean = false;
         super();
         while(true)
         {
            §§push(this);
            if(_loc5_ || Boolean(this))
            {
               if(param2 == null)
               {
                  §§push({});
                  break;
               }
            }
            §§push(param2);
            break;
         }
         §§pop().vars = §§pop();
         loop1:
         while(true)
         {
            if(!_loc6_)
            {
               while(true)
               {
                  if(this.vars.isGSVars)
                  {
                     if(_loc6_)
                     {
                        break;
                     }
                     this.vars = this.vars.vars;
                  }
                  this.§in § = this.§_-0A§ = param1;
                  while(true)
                  {
                     §§push(this);
                     if(_loc5_)
                     {
                        if(!this.vars.delay)
                        {
                           §§push(0);
                           break;
                        }
                     }
                     §§push(Number(this.vars.delay));
                     if(_loc5_)
                     {
                     }
                     break;
                  }
                  §§pop().§_-0Z§ = §§pop();
                  while(true)
                  {
                     §§push(this);
                     if(!(_loc6_ && Boolean(param1)))
                     {
                        if(!this.vars.timeScale)
                        {
                           §§push(1);
                           break;
                        }
                     }
                     §§push(Number(this.vars.timeScale));
                     if(_loc6_)
                     {
                     }
                     break;
                  }
                  §§pop().§_-0T§ = §§pop();
                  this.§break§ = Boolean(param1 == 0 && this.§_-0Z§ == 0 && this.vars.immediateRender != false);
                  this.§return§ = this.§finally§ = 0;
                  if(_loc5_ || Boolean(this))
                  {
                     break;
                  }
                  break loop1;
               }
            }
            this.data = this.vars.data;
            while(true)
            {
               §§push(override);
               if(!(_loc6_ && Boolean(param2)))
               {
                  if(!§§pop())
                  {
                     while(true)
                     {
                        while(true)
                        {
                           if(!(_loc6_ && Boolean(this)))
                           {
                              if(isNaN(§case§.§_-0g§))
                              {
                                 if(_loc5_)
                                 {
                                    break loop1;
                                 }
                                 break;
                              }
                              return;
                           }
                           break;
                        }
                        addr01b5:
                        §§push(§case§.§_-e§);
                        break;
                     }
                     var _loc3_:set = §§pop();
                     loop8:
                     while(true)
                     {
                        if(_loc5_ || Boolean(this))
                        {
                           _loc3_.§_-F§(this,_loc3_.§return§);
                           if(!_loc5_)
                           {
                              break;
                           }
                        }
                        while(true)
                        {
                           if(this.vars.reversed)
                           {
                              if(!_loc6_)
                              {
                                 break loop8;
                              }
                           }
                           §§goto(addr0211);
                        }
                        §§goto(addr0229);
                     }
                     this.each = true;
                     while(true)
                     {
                        if(_loc5_ || Boolean(param1))
                        {
                           addr0211:
                           if(this.vars.paused)
                           {
                              if(_loc5_ || Boolean(_loc3_))
                              {
                                 break loop9;
                              }
                           }
                           return;
                        }
                        addr0229:
                        this.paused = true;
                        return;
                     }
                     return;
                  }
                  addr018c:
                  §§push(this.vars.timeline is set);
               }
               if(§§pop())
               {
                  if(!_loc6_)
                  {
                     break;
                  }
               }
               else if(!this.vars.useFrames)
               {
                  §§push(§case§.§try §);
                  break loop6;
               }
               §§goto(addr01b5);
            }
            addr019f:
            §§push(this.vars.timeline);
            break loop6;
         }
         §case§.§_-0s§();
         while(true)
         {
            if(!(_loc6_ && Boolean(param1)))
            {
               override = true;
               if(!_loc5_)
               {
                  break;
               }
            }
            §§goto(addr018c);
         }
         §§goto(addr019f);
      }
      
      public function §case §() : void
      {
         var _loc1_:Boolean = true;
         var _loc2_:Boolean = false;
         while(true)
         {
            if(!(_loc2_ && Boolean(this)))
            {
               this.reversed = false;
               if(!(_loc1_ || _loc1_))
               {
                  break;
               }
            }
            this.paused = false;
            break;
         }
      }
      
      public function §extends§() : void
      {
         var _loc1_:Boolean = false;
         var _loc2_:Boolean = true;
         if(_loc2_ || Boolean(this))
         {
            this.paused = true;
         }
      }
      
      public function §_-0Q§() : void
      {
         var _loc1_:Boolean = false;
         var _loc2_:Boolean = true;
         if(!(_loc1_ && Boolean(this)))
         {
            this.paused = false;
         }
      }
      
      public function get(param1:Boolean = false, param2:Boolean = true) : void
      {
         var _loc3_:Boolean = false;
         var _loc4_:Boolean = true;
         while(true)
         {
            if(_loc4_)
            {
               this.reversed = false;
               if(_loc4_)
               {
                  this.paused = false;
                  if(_loc3_ && Boolean(this))
                  {
                     break;
                  }
               }
            }
            while(true)
            {
               §§push(this);
               if(_loc4_ || param1)
               {
                  if(!param1)
                  {
                     §§push(0);
                     break;
                  }
               }
               §§push(this.§_-0Z§);
               if(_loc4_ || param2)
               {
                  §§push(-§§pop());
                  if(!(_loc4_ || param2))
                  {
                     break;
                  }
               }
               §§push(Number(§§pop()));
               if(_loc4_)
               {
               }
               break;
            }
            §§pop().§_-0b§(§§pop(),param2);
            break;
         }
      }
      
      public function §_-n§(param1:Boolean = true) : void
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         loop0:
         while(true)
         {
            if(!(_loc2_ && _loc2_))
            {
               this.reversed = true;
               if(_loc2_ && Boolean(this))
               {
                  break;
               }
            }
            while(true)
            {
               §§push(param1);
               if(_loc3_ || _loc2_)
               {
                  if(§§pop())
                  {
                     if(!(_loc2_ && _loc3_))
                     {
                        break loop0;
                     }
                     break;
                  }
                  §§push(this.gc);
               }
               if(§§pop())
               {
                  if(!(_loc2_ && _loc3_))
                  {
                     this.setEnabled(true,false);
                  }
               }
               break;
            }
            return;
         }
         this.paused = false;
         if(_loc3_)
         {
         }
      }
      
      public function renderTime(param1:Number, param2:Boolean = false, param3:Boolean = false) : void
      {
      }
      
      public function §_-0e§(param1:Boolean = false, param2:Boolean = false) : void
      {
         var _loc3_:Boolean = false;
         var _loc4_:Boolean = true;
         if(!param1)
         {
            this.renderTime(this.§_-0S§,param2,false);
            return;
         }
         loop0:
         while(true)
         {
            while(true)
            {
               if(this.timeline.§_-05§)
               {
                  if(_loc3_ && param1)
                  {
                     break;
                  }
                  this.setEnabled(false,false);
                  if(!_loc4_)
                  {
                     break loop0;
                  }
               }
               else
               {
                  this.§break§ = false;
               }
               if(!param2)
               {
                  var _temp_12:* = Boolean(this.vars.onComplete);
                  while(true)
                  {
                     while(true)
                     {
                        §§push(_temp_12);
                        §§push(_temp_12);
                        if(!_loc3_)
                        {
                           if(§§pop())
                           {
                              §§pop();
                              break loop0;
                           }
                           §§goto(addr0082);
                        }
                        §§goto(addr00de);
                     }
                     §§goto(addr00f1);
                  }
                  §§goto(addr00f8);
               }
               return;
            }
            §§goto(addr011d);
         }
         loop2:
         while(true)
         {
            loop3:
            while(true)
            {
               loop5:
               while(true)
               {
                  §§push(this.§return§);
                  if(!(_loc3_ && _loc3_))
                  {
                     §§push(Boolean(§§pop() >= this.§_-0A§));
                     if(!_loc4_)
                     {
                        break loop2;
                     }
                     var _temp_4:* = §§pop();
                     while(true)
                     {
                        §§push(_temp_4);
                        §§push(_temp_4);
                        if(!(_loc3_ && param2))
                        {
                           if(§§pop())
                           {
                              §§pop();
                              if(!(_loc4_ || _loc3_))
                              {
                                 break;
                              }
                              §§push(!this.each);
                           }
                           if(§§pop())
                           {
                              this.vars.onComplete.apply(null,this.vars.onCompleteParams);
                              return;
                           }
                           var _temp_7:* = this.each;
                           §§push(_temp_7);
                           §§push(_temp_7);
                           if(_loc3_ && param2)
                           {
                              break loop5;
                           }
                        }
                        addr00de:
                        if(§§pop())
                        {
                           §§pop();
                           if(_loc4_ || param2)
                           {
                              break;
                           }
                           break loop1;
                        }
                        break loop3;
                     }
                  }
                  §§push(§§pop() == 0);
                  break loop3;
               }
               addr00f8:
               if(§§pop())
               {
                  break loop2;
               }
               addr011d:
               if(§§pop())
               {
                  if(_loc4_ || param2)
                  {
                     §§goto(addr012f);
                  }
               }
               return;
            }
            var _temp_3:* = §§pop();
            §§push(_temp_3);
            §§push(_temp_3);
            break loop5;
         }
         §§pop();
         while(true)
         {
            if(_loc4_ || param2)
            {
               break loop1;
            }
            addr012f:
            this.vars.onReverseComplete.apply(null,this.vars.onReverseCompleteParams);
            break;
         }
      }
      
      public function invalidate() : void
      {
      }
      
      public function setEnabled(param1:Boolean, param2:Boolean = false) : Boolean
      {
         var _loc3_:Boolean = false;
         var _loc4_:Boolean = true;
         §§push(this);
         §§push(param1);
         if(_loc4_)
         {
            §§push(!§§pop());
         }
         §§pop().gc = §§pop();
         loop0:
         while(true)
         {
            loop1:
            while(true)
            {
               loop4:
               while(true)
               {
                  loop6:
                  while(true)
                  {
                     §§push(param1);
                     if(_loc4_)
                     {
                        if(§§pop())
                        {
                           while(true)
                           {
                              if(!_loc3_)
                              {
                                 this.§break§ = Boolean(!this.§in§ && this.§return§ > 0 && this.§return§ < this.§_-0A§);
                                 var _temp_7:* = !param2;
                                 §§push(_temp_7);
                                 §§push(_temp_7);
                                 if(_loc3_)
                                 {
                                    break loop1;
                                 }
                                 if(!§§pop())
                                 {
                                    break loop0;
                                 }
                                 if(!_loc4_)
                                 {
                                    break;
                                 }
                                 §§pop();
                                 if(_loc3_ && Boolean(this))
                                 {
                                    break loop6;
                                 }
                              }
                              §§push(this.§ do§);
                              break;
                           }
                        }
                        else
                        {
                           this.§break§ = false;
                           while(true)
                           {
                              if(_loc4_)
                              {
                                 §§goto(addr00d0);
                              }
                              §§goto(addr0116);
                           }
                           §§goto(addr0117);
                        }
                     }
                     §§push(Boolean(§§pop()));
                     if(!_loc3_)
                     {
                        break loop0;
                     }
                     break loop4;
                  }
                  §§goto(addr010d);
               }
               §§goto(addr00d8);
            }
            while(true)
            {
               if(§§pop())
               {
                  if(!_loc4_)
                  {
                     break;
                  }
                  §§pop();
                  §§goto(addr00f2);
               }
               §§goto(addr0103);
            }
            §§goto(addr0117);
         }
         loop2:
         while(true)
         {
            if(§§pop())
            {
               if(!_loc3_)
               {
                  while(true)
                  {
                     §§push(this.timeline);
                     if(!(_loc3_ && Boolean(this)))
                     {
                        §§push(this);
                        §§push(this.§ for§);
                        if(_loc4_ || param1)
                        {
                           §§push(§§pop() - this.§_-0Z§);
                        }
                        §§pop().§_-F§(§§pop(),§§pop());
                        if(_loc4_)
                        {
                           addr00c2:
                           break loop2;
                        }
                        addr00f2:
                        §§push(this.§ do§);
                        if(_loc3_ && _loc3_)
                        {
                           break;
                        }
                        if(§§pop())
                        {
                           break loop2;
                        }
                        if(!_loc4_)
                        {
                           break loop2;
                        }
                        §§push(this.timeline);
                     }
                     §§pop().§_-0§(this,true);
                     break loop2;
                  }
               }
               else
               {
                  addr00d0:
                  §§push(param2);
                  if(_loc4_)
                  {
                     addr00d8:
                     var _temp_4:* = !§§pop();
                     §§push(_temp_4);
                     §§push(_temp_4);
                     break loop1;
                  }
               }
               §§goto(addr0117);
            }
            §§goto(addr00c2);
         }
         addr0116:
         addr0117:
         return §§pop();
      }
      
      public function §null§() : void
      {
         var _loc1_:Boolean = false;
         var _loc2_:Boolean = true;
         if(!(_loc1_ && _loc1_))
         {
            this.setEnabled(false,false);
         }
      }
      
      protected function §use§(param1:Boolean = true) : void
      {
         var _loc3_:Boolean = true;
         var _loc4_:Boolean = false;
         while(true)
         {
            if(!(_loc4_ && param1))
            {
               if(!param1)
               {
                  §§push(this.timeline);
                  break;
               }
            }
            §§push(this);
            break;
         }
         var _loc2_:§_-08§ = §§pop();
         while(_loc2_)
         {
            _loc2_.§_-1-§ = true;
            if(!(_loc3_ || _loc3_))
            {
               break;
            }
            _loc2_ = _loc2_.timeline;
         }
      }
      
      protected function §_-0b§(param1:Number, param2:Boolean = false) : void
      {
         var _loc5_:Boolean = false;
         var _loc6_:Boolean = true;
         var _loc3_:Number = NaN;
         var _loc4_:Number = NaN;
         loop0:
         while(true)
         {
            loop1:
            while(true)
            {
               if(_loc6_ || Boolean(param1))
               {
                  §§push(this.timeline);
                  if(!(_loc6_ || param2))
                  {
                     break;
                  }
                  if(!§§pop())
                  {
                     break loop0;
                  }
               }
               loop2:
               while(true)
               {
                  loop3:
                  while(true)
                  {
                     while(true)
                     {
                        §§push(this.§in§);
                        if(_loc6_)
                        {
                           if(§§pop())
                           {
                              §§push(this.§var§);
                              if(!(_loc6_ || Boolean(_loc3_)))
                              {
                                 break;
                              }
                           }
                           else
                           {
                              §§push(this.timeline);
                              if(_loc5_ && param2)
                              {
                                 break loop1;
                              }
                              §§push(Number(§§pop().§return§));
                              if(!_loc6_)
                              {
                                 break loop3;
                              }
                           }
                           _loc3_ = §§pop();
                           §§push(this.each);
                           if(_loc6_)
                           {
                              if(!§§pop())
                              {
                                 §§push(this);
                                 §§push(_loc3_);
                                 if(_loc6_ || Boolean(this))
                                 {
                                    §§push(param1);
                                    if(!_loc5_)
                                    {
                                       §§push(§§pop() / this.§_-0T§);
                                    }
                                    §§push(§§pop() - §§pop());
                                 }
                                 §§pop().§ for§ = §§pop();
                                 if(!_loc5_)
                                 {
                                    break loop2;
                                 }
                                 break loop0;
                              }
                              §§push(this.§_-1-§);
                           }
                        }
                        if(§§pop())
                        {
                           if(!(_loc5_ && Boolean(this)))
                           {
                              §§push(this.§_-0S§);
                              break;
                           }
                           break loop2;
                        }
                        §§push(this.§_-0A§);
                        if(!_loc6_)
                        {
                           break loop3;
                        }
                        _loc4_ = Number(§§pop());
                        while(true)
                        {
                           if(!_loc5_)
                           {
                              §§push(this);
                              §§push(_loc3_);
                              if(!_loc5_)
                              {
                                 §§push(_loc4_);
                                 if(!(_loc5_ && Boolean(_loc3_)))
                                 {
                                    while(true)
                                    {
                                       §§push(param1);
                                       if(_loc6_)
                                       {
                                          §§push(§§pop() - §§pop());
                                          if(!_loc6_)
                                          {
                                             break;
                                          }
                                          §§push(this.§_-0T§);
                                       }
                                       §§push(§§pop() / §§pop());
                                       break;
                                    }
                                 }
                                 §§push(§§pop() - §§pop());
                              }
                              §§pop().§ for§ = §§pop();
                              break loop2;
                           }
                           addr014c:
                           §§push(this.§return§);
                           break loop3;
                        }
                        §§goto(addr015a);
                     }
                     §§push(Number(§§pop()));
                     if(!(_loc6_ || Boolean(_loc3_)))
                     {
                        §§goto(addr00cb);
                     }
                     §§goto(addr00cc);
                  }
                  if(§§pop() != param1)
                  {
                     if(!_loc5_)
                     {
                        addr015a:
                        this.renderTime(param1,param2,false);
                     }
                  }
                  break loop0;
               }
               §§push(this.timeline);
               break;
            }
            while(true)
            {
               if(!§§pop().§_-1-§)
               {
                  if(!_loc6_)
                  {
                     break;
                  }
                  this.§use§(false);
               }
               §§goto(addr014c);
            }
            §§goto(addr015a);
         }
      }
      
      public function get delay() : Number
      {
         return this.§_-0Z§;
      }
      
      public function set delay(param1:Number) : void
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         while(true)
         {
            if(!(_loc2_ && Boolean(this)))
            {
               §§push(this);
               §§push(this.§_-0i§);
               if(!_loc2_)
               {
                  §§push(param1);
                  if(!(_loc2_ && Boolean(this)))
                  {
                     §§push(§§pop() - this.§_-0Z§);
                  }
                  §§push(§§pop() + §§pop());
               }
               §§pop().§_-0i§ = §§pop();
               if(_loc2_ && _loc2_)
               {
                  break;
               }
            }
            this.§_-0Z§ = param1;
            break;
         }
      }
      
      public function get §_-0x§() : Number
      {
         return this.§in §;
      }
      
      public function set §_-0x§(param1:Number) : void
      {
         var _loc4_:Boolean = true;
         var _loc5_:Boolean = false;
         §§push(param1);
         if(_loc4_)
         {
            §§push(§§pop() / this.§in §);
            if(!(_loc5_ && Boolean(this)))
            {
               §§push(Number(§§pop()));
            }
         }
         var _loc2_:* = §§pop();
         this.§in § = this.§_-0A§ = param1;
         this.§use§(true);
         loop0:
         while(true)
         {
            while(true)
            {
               §§push(this.§break§);
               if(_loc4_)
               {
                  var _temp_4:* = Boolean(§§pop());
                  §§push(_temp_4);
                  §§push(_temp_4);
                  if(_loc5_ && Boolean(_loc2_))
                  {
                     break;
                  }
                  if(!§§pop())
                  {
                     break loop0;
                  }
               }
               §§pop();
               while(true)
               {
                  addr0093:
                  if(_loc4_)
                  {
                     addr009d:
                     §§push(this.§in§);
                     if(!_loc5_)
                     {
                        §§push(!§§pop());
                        break loop0;
                     }
                     §§push(!§§pop());
                     break;
                  }
                  §§push(param1 == 0);
                  if(_loc5_)
                  {
                     break;
                  }
                  §§goto(addr009d);
               }
               §§goto(addr009e);
            }
            if(§§pop())
            {
               if(!_loc5_)
               {
                  §§pop();
                  §§goto(addr0093);
               }
            }
            addr009e:
            if(§§pop())
            {
               §§push(this);
               §§push(this.§return§);
               if(_loc4_)
               {
                  §§push(§§pop() * _loc2_);
               }
               §§pop().§_-0b§(§§pop(),true);
            }
            return;
         }
         var _temp_3:* = §§pop();
         §§push(_temp_3);
         §§push(_temp_3);
         break loop1;
      }
      
      public function get §_-0S§() : Number
      {
         return this.§_-0A§;
      }
      
      public function set §_-0S§(param1:Number) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         if(!(_loc3_ && Boolean(param1)))
         {
            this.§_-0x§ = param1;
         }
      }
      
      public function get §_-0L§() : Number
      {
         return this.§finally§;
      }
      
      public function set §_-0L§(param1:Number) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         if(!_loc3_)
         {
            this.§_-0b§(param1,false);
         }
      }
      
      public function get §true §() : Number
      {
         return this.§return§;
      }
      
      public function set §true §(param1:Number) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         if(!(_loc3_ && Boolean(param1)))
         {
            this.§_-0b§(param1,false);
         }
      }
      
      public function get §_-0i§() : Number
      {
         return this.§ for§;
      }
      
      public function set §_-0i§(param1:Number) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         loop0:
         while(true)
         {
            loop1:
            while(true)
            {
               loop2:
               while(true)
               {
                  while(true)
                  {
                     if(_loc2_)
                     {
                        §§push(this.timeline);
                        if(_loc3_ && _loc2_)
                        {
                           break;
                        }
                        var _temp_6:* = §§pop() != null;
                        §§push(_temp_6);
                        §§push(_temp_6);
                        if(_loc3_ && Boolean(this))
                        {
                           break loop2;
                        }
                        if(!§§pop())
                        {
                           break loop1;
                        }
                        §§pop();
                        if(!(_loc2_ || _loc3_))
                        {
                           break loop0;
                        }
                     }
                     var _temp_9:* = param1 != this.§ for§;
                     §§push(_temp_9);
                     §§push(_temp_9);
                     break loop2;
                  }
                  §§goto(addr008b);
               }
               if(!§§pop())
               {
                  §§pop();
                  if(!(_loc3_ && Boolean(this)))
                  {
                     §§push(this.gc);
                     if(!_loc3_)
                     {
                        §§push(Boolean(§§pop()));
                     }
                     break;
                  }
                  return;
               }
               break;
            }
            if(§§pop())
            {
               if(_loc2_ || Boolean(param1))
               {
                  addr008b:
                  §§push(this.timeline);
                  §§push(this);
                  §§push(param1);
                  if(_loc2_ || _loc3_)
                  {
                     §§push(§§pop() - this.§_-0Z§);
                  }
                  §§pop().§_-F§(§§pop(),§§pop());
                  if(!(_loc3_ && Boolean(this)))
                  {
                     break;
                  }
               }
            }
            else
            {
               this.§ for§ = param1;
            }
            return;
         }
      }
      
      public function get reversed() : Boolean
      {
         return this.each;
      }
      
      public function set reversed(param1:Boolean) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         while(true)
         {
            if(!(_loc3_ && Boolean(this)))
            {
               if(param1 == this.each)
               {
                  break;
               }
               if(_loc3_)
               {
                  break;
               }
            }
            this.each = param1;
            if(!_loc3_)
            {
               this.§_-0b§(this.§return§,true);
            }
            break;
         }
      }
      
      public function get paused() : Boolean
      {
         return this.§in§;
      }
      
      public function set paused(param1:Boolean) : void
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         loop0:
         while(true)
         {
            loop1:
            while(true)
            {
               §§push(param1);
               §§push(this.§in§);
               if(!(_loc2_ && _loc3_))
               {
                  var _temp_2:* = §§pop() != §§pop();
                  §§push(_temp_2);
                  §§push(_temp_2);
                  if(_loc3_)
                  {
                     while(true)
                     {
                        if(§§pop())
                        {
                           if(!_loc3_)
                           {
                              break;
                           }
                           §§pop();
                           §§push(Boolean(this.timeline));
                        }
                        if(§§pop())
                        {
                           addr0094:
                           if(_loc3_)
                           {
                              §§push(param1);
                              break;
                           }
                           this.§var§ = NaN;
                           if(_loc3_)
                           {
                              this.§use§(false);
                              if(_loc2_)
                              {
                                 break loop0;
                              }
                              this.§in§ = param1;
                              if(!_loc3_)
                              {
                                 break loop1;
                              }
                              this.§break§ = Boolean(!this.§in§ && this.§return§ > 0 && this.§return§ < this.§_-0A§);
                              if(!_loc3_)
                              {
                                 break loop0;
                              }
                           }
                        }
                        addr00ea:
                     }
                     if(§§pop())
                     {
                        if(_loc2_)
                        {
                           break;
                        }
                        this.§var§ = this.timeline.§function§;
                        §§goto(addr00a9);
                     }
                     else
                     {
                        §§push(this);
                        §§push(this.§ for§);
                        if(_loc3_ || _loc3_)
                        {
                           §§push(this.timeline.§function§);
                           if(!_loc2_)
                           {
                              §§push(§§pop() - this.§var§);
                           }
                           §§push(§§pop() + §§pop());
                        }
                        §§pop().§ for§ = §§pop();
                        if(_loc2_ && param1)
                        {
                           break loop0;
                        }
                        §§goto(addr0094);
                     }
                  }
               }
               if(§§pop())
               {
                  §§pop();
                  break;
               }
               addr00f6:
               if(§§pop())
               {
                  if(!_loc2_)
                  {
                     this.setEnabled(true,false);
                  }
               }
               break loop0;
            }
            §§goto(addr00f6);
         }
      }
   }
}

