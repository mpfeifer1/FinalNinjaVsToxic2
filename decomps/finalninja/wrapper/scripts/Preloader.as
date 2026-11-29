package
{
   import §_-0k§.§case§;
   import §_-Y§.§implements§;
   import flash.display.DisplayObject;
   import flash.display.Loader;
   import flash.display.MovieClip;
   import flash.display.StageAlign;
   import flash.display.StageScaleMode;
   import flash.events.Event;
   import flash.events.IOErrorEvent;
   import flash.events.ProgressEvent;
   import flash.net.URLRequest;
   import flash.utils.getDefinitionByName;
   import §package§.*;
   
   [SWF(width="550",height="400",backgroundColor="#ffffff",frameRate="30")]
   public class Preloader extends MovieClip
   {
      
      private var § var§:preloader;
      
      private var § get§:String;
      
      private var §get §:String;
      
      public function Preloader()
      {
         var _loc4_:Boolean = false;
         var _loc5_:Boolean = true;
         super();
         loop0:
         while(true)
         {
            if(_loc5_)
            {
               while(true)
               {
                  if(stage)
                  {
                     stage.scaleMode = StageScaleMode.NO_SCALE;
                     stage.align = StageAlign.TOP_LEFT;
                     if(!_loc5_)
                     {
                        break;
                     }
                  }
                  §_-h§.§class§([§for§]);
                  if(_loc5_)
                  {
                     break;
                  }
                  break loop0;
               }
            }
            this.§ get§ = root.loaderInfo.parameters["game_name"];
            this.§get § = root.loaderInfo.parameters["game_reference_id"];
            break;
         }
         this.§ var§ = new preloader();
         while(true)
         {
            §§push(this.§ var§);
            if(!(_loc4_ && Boolean(_loc2_)))
            {
               §§pop().x = 10;
               if(!_loc5_)
               {
                  break;
               }
               §§push(this.§ var§);
            }
            §§pop().y = stage.stageHeight - 70;
            break;
         }
         loop3:
         while(true)
         {
            while(true)
            {
               §§push(this.§ get§);
               if(!(_loc4_ && Boolean(_loc2_)))
               {
                  if(§§pop() == "null")
                  {
                     §§push("The game");
                     break;
                  }
                  §§push(this.§ get§);
                  if(_loc4_ && Boolean(_loc3_))
                  {
                     break loop3;
                  }
               }
               §§push(§§pop());
               if(!(_loc4_ && Boolean(_loc1_)))
               {
                  break;
               }
               break loop3;
            }
            §§push(§§pop());
            break;
         }
         var _loc1_:* = §§pop();
         if(!_loc4_)
         {
            this.§ var§.§_-03§.text = _loc1_ + " is loading...";
         }
         var _loc2_:Loader = new Loader();
         while(true)
         {
            §§push("http://cdn.nitrome.com/images/thumbnails/ico_");
            if(!(_loc4_ && Boolean(_loc2_)))
            {
               §§push(§§pop() + this.§get §);
               if(!(_loc5_ || Boolean(this)))
               {
                  break;
               }
            }
            §§push(§§pop() + ".png");
            break;
         }
         var _loc3_:* = §§pop();
         _loc2_.load(new URLRequest(_loc3_));
         loop6:
         while(true)
         {
            while(true)
            {
               if(!_loc4_)
               {
                  _loc2_.contentLoaderInfo.addEventListener(Event.COMPLETE,this.§_-11§);
                  if(!_loc4_)
                  {
                     _loc2_.contentLoaderInfo.addEventListener(IOErrorEvent.IO_ERROR,this.§while§);
                     if(!_loc5_)
                     {
                        break;
                     }
                     §§push(this.§ var§);
                     if(!_loc5_)
                     {
                        break loop6;
                     }
                     §§pop().§_-T§.addChild(_loc2_);
                  }
               }
               §§push(this.§ var§);
               if(!(_loc4_ && Boolean(_loc1_)))
               {
                  §§pop().§_-T§.alpha = 0;
                  §§push(this.§ var§);
                  if(!_loc5_)
                  {
                     break loop6;
                  }
               }
               §§pop().§continue§.alpha = 0;
               §§goto(addr01c4);
            }
            addChild(this.§ var§);
            while(true)
            {
               if(_loc5_)
               {
                  addr01c4:
                  if(!_loc4_)
                  {
                     §§push(this.§ var§);
                     break loop6;
                  }
                  §case§.§_-x§(this.§ var§,0.4,{
                     "alpha":1,
                     "ease":§implements§.§catch§
                  });
                  while(true)
                  {
                     if(!_loc4_)
                     {
                        addEventListener(Event.ENTER_FRAME,this.§_-0m§);
                        if(!(_loc5_ || Boolean(_loc1_)))
                        {
                           break;
                        }
                     }
                     loaderInfo.addEventListener(ProgressEvent.PROGRESS,this.§_-w§);
                     if(_loc5_)
                     {
                        break;
                     }
                     return;
                  }
                  §§goto(addr021b);
               }
               addr021b:
               loaderInfo.addEventListener(IOErrorEvent.IO_ERROR,this.§while§);
               return;
            }
            return;
         }
         §§pop().alpha = 0;
         break loop7;
      }
      
      private function §_-11§(param1:Event = null) : void
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         if(!(_loc2_ && _loc2_))
         {
            §case§.§_-x§(this.§ var§.§continue§,1.5,{
               "alpha":1,
               "ease":§implements§.§catch§
            });
            if(_loc3_)
            {
               §case§.§_-x§(this.§ var§.§_-T§,1.5,{
                  "alpha":1,
                  "ease":§implements§.§catch§
               });
            }
         }
      }
      
      private function §_-7§(param1:Event) : void
      {
      }
      
      private function §while§(param1:IOErrorEvent) : void
      {
      }
      
      private function §_-w§(param1:ProgressEvent) : void
      {
         var _loc3_:Boolean = false;
         var _loc4_:Boolean = true;
         var _loc2_:int = Math.floor(root.loaderInfo.bytesLoaded / root.loaderInfo.bytesTotal * 100);
         if(_loc4_)
         {
            while(true)
            {
               §§push(this.§ var§);
               if(_loc4_ || Boolean(this))
               {
                  §§pop().§_-04§.width = Math.floor(_loc2_ / 100 * 509);
                  if(_loc3_ && Boolean(param1))
                  {
                     break;
                  }
                  §§push(this.§ var§);
               }
               §§pop().§_-0o§.text = _loc2_ + "%";
               break;
            }
         }
      }
      
      private function §_-0m§(param1:Event) : void
      {
         var _loc2_:Boolean = true;
         var _loc3_:Boolean = false;
         while(true)
         {
            if(_loc2_)
            {
               if(currentFrame != totalFrames)
               {
                  break;
               }
               if(_loc3_ && Boolean(this))
               {
                  break;
               }
            }
            stop();
            if(_loc2_)
            {
               this.dynamic();
            }
            break;
         }
      }
      
      private function dynamic() : void
      {
         var _loc1_:Boolean = false;
         var _loc2_:Boolean = true;
         while(true)
         {
            if(_loc2_)
            {
               removeEventListener(Event.ENTER_FRAME,this.§_-0m§);
               if(_loc2_ || _loc1_)
               {
                  loaderInfo.removeEventListener(ProgressEvent.PROGRESS,this.§_-w§);
                  if(!(_loc2_ || Boolean(this)))
                  {
                     break;
                  }
               }
               loaderInfo.removeEventListener(IOErrorEvent.IO_ERROR,this.§while§);
               if(_loc1_ && _loc2_)
               {
                  break;
               }
            }
            §case§.§_-x§(this.§ var§,1.5,{
               "tint":16777215,
               "ease":§implements§.§catch§,
               "onComplete":this.§do §
            });
            break;
         }
      }
      
      private function §do §() : void
      {
         var _loc2_:Boolean = false;
         var _loc3_:Boolean = true;
         if(!_loc2_)
         {
            removeChild(this.§ var§);
         }
         var _loc1_:Class = getDefinitionByName("Main") as Class;
         if(!_loc2_)
         {
            addChild(new _loc1_() as DisplayObject);
         }
      }
   }
}

