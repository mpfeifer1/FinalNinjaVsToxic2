package §package§
{
   import § each§.*;
   import §_-0k§.*;
   import flash.display.*;
   import flash.geom.ColorTransform;
   import flash.geom.Transform;
   
   public class §for§ extends §_-h§
   {
      
      public static const API:Number = 1;
      
      protected static var §true§:Array;
      
      var _loc1_:Boolean = false;
      var _loc2_:Boolean = true;
      if(!_loc1_)
      {
         API = 1;
         if(!_loc1_)
         {
            §true§ = ["redMultiplier","greenMultiplier","blueMultiplier","alphaMultiplier","redOffset","greenOffset","blueOffset","alphaOffset"];
         }
      }
      
      protected var §try§:Transform;
      
      public function §for§()
      {
         var _loc1_:Boolean = false;
         var _loc2_:Boolean = true;
         while(true)
         {
            if(_loc2_)
            {
               super();
               if(_loc1_ && _loc2_)
               {
                  break;
               }
            }
            this.propName = "tint";
            if(_loc2_)
            {
               break;
            }
            return;
         }
         this.overwriteProps = ["tint"];
      }
      
      override public function onInitTween(param1:Object, param2:*, param3:§case§) : Boolean
      {
         var _loc6_:Boolean = true;
         var _loc7_:Boolean = false;
         while(true)
         {
            if(_loc6_)
            {
               §§push(param1 is DisplayObject);
               if(!(_loc7_ && Boolean(this)))
               {
                  if(§§pop())
                  {
                     break;
                  }
                  if(!_loc6_)
                  {
                     break;
                  }
                  return false;
               }
            }
            break;
         }
         var _loc4_:ColorTransform = new ColorTransform();
         loop1:
         while(true)
         {
            loop2:
            while(true)
            {
               while(true)
               {
                  if(_loc6_ || Boolean(param3))
                  {
                     §§push(param2 == null);
                     if(_loc6_)
                     {
                        §§push(!§§pop());
                        if(!_loc6_)
                        {
                           break loop2;
                        }
                        var _temp_5:* = §§pop();
                        §§push(_temp_5);
                        if(!_temp_5)
                        {
                           break;
                        }
                        if(_loc7_ && Boolean(param1))
                        {
                           break loop2;
                        }
                     }
                     §§pop();
                     if(!(_loc6_ || Boolean(param3)))
                     {
                        break loop1;
                     }
                  }
                  §§push(param3.vars.removeTint == true);
                  if(_loc6_ || Boolean(param3))
                  {
                     break loop2;
                  }
                  break;
               }
               if(!§§pop())
               {
                  break loop1;
               }
               if(!_loc6_)
               {
                  break loop1;
               }
               _loc4_.color = uint(param2);
               if(!(_loc7_ && Boolean(param1)))
               {
                  break loop1;
               }
               §§goto(addr00d9);
            }
            §§push(!§§pop());
            break loop4;
         }
         this.§try§ = DisplayObject(param1).transform;
         addr00d9:
         var _loc5_:ColorTransform = this.§try§.colorTransform;
         while(true)
         {
            if(_loc6_ || Boolean(param3))
            {
               _loc4_.alphaMultiplier = _loc5_.alphaMultiplier;
               if(!(_loc6_ || Boolean(param2)))
               {
                  break;
               }
               _loc4_.alphaOffset = _loc5_.alphaOffset;
               if(!_loc6_)
               {
                  break;
               }
            }
            this.§_-l§(_loc5_,_loc4_);
            break;
         }
         return true;
      }
      
      public function §_-l§(param1:ColorTransform, param2:ColorTransform) : void
      {
         var _loc7_:Boolean = false;
         var _loc8_:Boolean = true;
         var _loc4_:String = null;
         var _loc3_:* = int(§true§.length);
         var _loc5_:* = int(§_-5§.length);
         do
         {
            §§push(_loc3_);
            if(_loc8_ || Boolean(param2))
            {
               var _temp_2:* = §§pop();
               §§push(_temp_2);
               §§push(_temp_2);
               if(_loc8_)
               {
                  §§push(int(int(§§pop()) - 1));
               }
               _loc3_ = §§pop();
            }
            if(!§§pop())
            {
               break;
            }
            _loc4_ = §true§[_loc3_];
            if(!(_loc7_ && Boolean(this)))
            {
               if(param1[_loc4_] == param2[_loc4_])
               {
                  continue;
               }
               if(!(_loc8_ || Boolean(_loc3_)))
               {
                  break;
               }
            }
            var _loc6_:Number;
            §_-5§[_loc6_ = _loc5_++] = new include(param1,_loc4_,param1[_loc4_],param2[_loc4_] - param1[_loc4_],"tint",false);
         }
         while(_loc8_ || Boolean(param2));
      }
      
      override public function set changeFactor(param1:Number) : void
      {
         var _loc5_:Boolean = false;
         var _loc6_:Boolean = true;
         var _loc2_:ColorTransform = null;
         var _loc3_:include = null;
         var _loc4_:* = 0;
         while(true)
         {
            if(_loc6_)
            {
               if(!this.§try§)
               {
                  break;
               }
            }
            _loc2_ = this.§try§.colorTransform;
            if(!_loc5_)
            {
               _loc4_ = int(§_-5§.length);
            }
            while(true)
            {
               while(true)
               {
                  §§push(_loc4_);
                  if(!(_loc5_ && Boolean(this)))
                  {
                     §§push(int(int(§§pop()) - 1));
                     if(!(_loc5_ && Boolean(this)))
                     {
                        var _temp_3:* = §§pop();
                        §§push(_temp_3);
                        §§push(_temp_3);
                        if(!_loc5_)
                        {
                           §§push(int(§§pop()));
                           if(_loc5_)
                           {
                              break;
                           }
                        }
                        _loc4_ = §§pop();
                     }
                  }
                  §§push(-1);
                  break;
               }
               if(§§pop() <= §§pop())
               {
                  break;
               }
               _loc3_ = §_-5§[_loc4_];
               if(_loc6_ || Boolean(_loc3_))
               {
                  _loc2_[_loc3_.§ use§] = _loc3_.start + _loc3_.§_-0p§ * param1;
               }
            }
            if(!_loc5_)
            {
               this.§try§.colorTransform = _loc2_;
            }
            break;
         }
      }
   }
}

