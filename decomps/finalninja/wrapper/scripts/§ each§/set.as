package § each§
{
   public class set extends §_-08§
   {
      
      protected var §use §:§_-08§;
      
      protected var §_-0a§:§_-08§;
      
      public var §_-05§:Boolean;
      
      public function set(param1:Object = null)
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         if(_loc3_)
         {
            super(0,param1);
         }
      }
      
      public function §_-F§(param1:§_-08§, param2:* = 0) : §_-08§
      {
         var _loc4_:Boolean = true;
         var _loc5_:Boolean = false;
         var _loc3_:set = param1.timeline;
         loop0:
         while(true)
         {
            loop1:
            while(true)
            {
               loop2:
               while(true)
               {
                  loop6:
                  while(true)
                  {
                     while(true)
                     {
                        if(!_loc5_)
                        {
                           §§push(param1.§ do§);
                           if(_loc5_)
                           {
                              break;
                           }
                           var _temp_4:* = !§§pop();
                           §§push(_temp_4);
                           §§push(_temp_4);
                           if(_loc5_ && Boolean(_loc3_))
                           {
                              break loop6;
                           }
                           if(§§pop())
                           {
                              §§pop();
                              §§push(Boolean(_loc3_));
                              if(!_loc4_)
                              {
                                 break loop2;
                              }
                           }
                           if(§§pop())
                           {
                              _loc3_.§_-0§(param1,true);
                           }
                           param1.timeline = this;
                           param1.§ for§ = Number(param2) + param1.delay;
                           §§push(param1.gc);
                           if(_loc5_ && Boolean(param1))
                           {
                              break loop1;
                           }
                           if(§§pop())
                           {
                              if(!_loc4_)
                              {
                                 break loop0;
                              }
                              param1.setEnabled(true,true);
                           }
                        }
                        §§push(param1.§in§);
                        if(!(_loc5_ && Boolean(_loc3_)))
                        {
                           break;
                        }
                        break loop1;
                     }
                     §§push(Boolean(§§pop()));
                     break loop2;
                  }
                  if(§§pop())
                  {
                     §§pop();
                     if(_loc4_ || Boolean(param1))
                     {
                        §§push(_loc3_ != this);
                        break loop1;
                     }
                     break loop0;
                  }
                  break loop1;
               }
               var _temp_2:* = §§pop();
               §§push(_temp_2);
               §§push(_temp_2);
               break loop6;
            }
            if(§§pop())
            {
               §§push(param1);
               §§push(param1.§ for§);
               if(!_loc5_)
               {
                  loop3:
                  while(true)
                  {
                     while(true)
                     {
                        §§push(this.§function§);
                        if(!(_loc5_ && Boolean(this)))
                        {
                           §§push(param1.§ for§);
                           if(_loc5_)
                           {
                              break;
                           }
                           §§push(§§pop() - §§pop());
                           if(_loc5_)
                           {
                              break loop3;
                           }
                        }
                        §§push(param1.§_-0T§);
                        break;
                     }
                     §§push(§§pop() / §§pop());
                     break;
                  }
               }
               §§pop().§var§ = §§pop();
            }
            while(true)
            {
               §§push(this.§_-0a§);
               if(!_loc5_)
               {
                  if(!§§pop())
                  {
                     this.§use § = param1;
                     break;
                  }
                  §§push(this.§_-0a§);
               }
               §§pop().§if § = param1;
               break;
            }
            param1.§_-y§ = this.§_-0a§;
            this.§_-0a§ = param1;
            param1.§if § = null;
            if(_loc4_)
            {
               param1.§ do§ = false;
            }
            break;
         }
         return param1;
      }
      
      public function §_-0§(param1:§_-08§, param2:Boolean = false) : void
      {
         var _loc3_:Boolean = true;
         var _loc4_:Boolean = false;
         loop0:
         while(true)
         {
            while(true)
            {
               if(!_loc4_)
               {
                  §§push(param1.§ do§);
                  if(!_loc4_)
                  {
                     if(§§pop())
                     {
                        return;
                     }
                     §§push(param2);
                  }
                  if(!§§pop())
                  {
                     break;
                  }
                  break loop0;
               }
               break;
            }
            param1.setEnabled(false,true);
            break;
         }
         while(true)
         {
            §§push(param1.§if §);
            if(!_loc4_)
            {
               if(!§§pop())
               {
                  if(this.§_-0a§ == param1)
                  {
                     this.§_-0a§ = param1.§_-y§;
                  }
                  break;
               }
               if(!_loc3_)
               {
                  break;
               }
               §§push(param1.§if §);
            }
            §§pop().§_-y§ = param1.§_-y§;
            break;
         }
         while(true)
         {
            §§push(param1.§_-y§);
            if(_loc3_)
            {
               if(§§pop())
               {
                  if(!(_loc4_ && param2))
                  {
                     addr0093:
                     param1.§_-y§.§if § = param1.§if §;
                     break;
                  }
               }
               else
               {
                  if(this.§use § != param1)
                  {
                     break;
                  }
                  if(!_loc3_)
                  {
                     break;
                  }
               }
               this.§use § = param1.§if §;
               break;
            }
            §§goto(addr0093);
         }
         param1.§ do§ = true;
      }
      
      override public function renderTime(param1:Number, param2:Boolean = false, param3:Boolean = false) : void
      {
         var _loc7_:Boolean = false;
         var _loc8_:Boolean = true;
         var _loc5_:* = NaN;
         var _loc6_:§_-08§ = null;
         var _loc4_:§_-08§ = this.§use §;
         if(!_loc7_)
         {
            this.§return§ = param1;
            if(_loc8_ || Boolean(this))
            {
               this.§finally§ = param1;
            }
         }
         loop0:
         for(; _loc4_; _loc4_ = _loc6_)
         {
            _loc6_ = _loc4_.§if §;
            loop1:
            while(true)
            {
               loop2:
               while(true)
               {
                  loop4:
                  while(true)
                  {
                     while(true)
                     {
                        if(_loc8_)
                        {
                           §§push(_loc4_.§break§);
                           if(_loc7_)
                           {
                              break;
                           }
                           var _temp_11:* = §§pop();
                           §§push(_temp_11);
                           §§push(_temp_11);
                           if(_loc7_)
                           {
                              break loop4;
                           }
                           if(§§pop())
                           {
                              break loop2;
                           }
                           §§pop();
                           if(!_loc8_)
                           {
                              break loop1;
                           }
                        }
                        while(true)
                        {
                           while(true)
                           {
                              while(true)
                              {
                                 §§push(param1);
                                 if(!(_loc7_ && param3))
                                 {
                                    var _temp_13:* = §§pop() >= _loc4_.§ for§;
                                    while(true)
                                    {
                                       §§push(_temp_13);
                                       §§push(_temp_13);
                                       if(_loc8_)
                                       {
                                          break loop4;
                                       }
                                       §§goto(addr00aa);
                                    }
                                    §§goto(addr00bf);
                                 }
                                 §§goto(addr013b);
                              }
                              §§goto(addr0157);
                           }
                           §§goto(addr0168);
                        }
                        §§goto(addr0158);
                     }
                     §§goto(addr00d9);
                  }
                  while(true)
                  {
                     if(§§pop())
                     {
                        §§pop();
                        §§push(_loc4_.§in§);
                        if(_loc7_)
                        {
                           break loop2;
                        }
                        §§push(!§§pop());
                        if(!(_loc8_ || Boolean(param1)))
                        {
                           break;
                        }
                     }
                     var _temp_10:* = §§pop();
                     addr00aa:
                     §§push(_temp_10);
                     if(!_temp_10)
                     {
                        break loop2;
                     }
                     if(_loc8_)
                     {
                        §§pop();
                        if(!_loc7_)
                        {
                           §§push(_loc4_.gc);
                           break;
                        }
                        break loop1;
                     }
                     §§goto(addr0127);
                  }
                  addr00bf:
                  §§push(!§§pop());
                  if(!_loc7_)
                  {
                     break;
                  }
                  §§goto(addr0127);
               }
               if(§§pop())
               {
                  addr00d9:
                  if(!_loc4_.each)
                  {
                     if(_loc8_ || Boolean(param1))
                     {
                        break;
                     }
                  }
                  else
                  {
                     addr0127:
                     while(true)
                     {
                        if(_loc4_.§_-1-§)
                        {
                           if(!_loc8_)
                           {
                              break;
                           }
                           §§push(_loc4_.§_-0S§);
                           if(_loc8_)
                           {
                              addr013b:
                              §§push(Number(§§pop()));
                              if(_loc8_)
                              {
                              }
                              addr0157:
                              §§push(Number(§§pop()));
                           }
                        }
                        else
                        {
                           §§push(_loc4_.§_-0A§);
                           if(_loc8_)
                           {
                              §§push(Number(§§pop()));
                              if(_loc8_)
                              {
                                 §§goto(addr0157);
                              }
                           }
                        }
                        addr0158:
                        _loc5_ = §§pop();
                        if(!(_loc7_ && Boolean(this)))
                        {
                           break;
                        }
                        continue loop0;
                     }
                  }
                  addr0168:
                  §§push(_loc4_);
                  §§push(_loc5_);
                  if(_loc8_ || Boolean(this))
                  {
                     loop6:
                     while(true)
                     {
                        while(true)
                        {
                           §§push(param1);
                           if(_loc8_)
                           {
                              §§push(_loc4_.§ for§);
                              if(_loc7_ && param2)
                              {
                                 break;
                              }
                              §§push(§§pop() - §§pop());
                              if(_loc7_ && param2)
                              {
                                 break loop6;
                              }
                           }
                           §§push(_loc4_.§_-0T§);
                           break;
                        }
                        §§push(§§pop() * §§pop());
                        break;
                     }
                  }
                  §§pop().renderTime(§§pop(),param2,false);
               }
               continue loop0;
            }
            §§push(_loc4_);
            §§push(param1);
            if(_loc8_ || param2)
            {
               while(true)
               {
                  §§push(_loc4_.§ for§);
                  if(_loc8_ || param3)
                  {
                     §§push(§§pop() - §§pop());
                     if(_loc7_)
                     {
                        break;
                     }
                     §§push(_loc4_.§_-0T§);
                  }
                  §§push(§§pop() * §§pop());
                  break;
               }
            }
            §§pop().renderTime(§§pop(),param2,false);
         }
      }
      
      public function get §function§() : Number
      {
         return this.§return§;
      }
   }
}

